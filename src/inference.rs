use anyhow::{anyhow, Context, Result};
use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::sampling::LlamaSampler;
use std::num::NonZeroU32;
use crate::download::RemoteModel;
use std::pin::pin;
use std::sync::mpsc::{self, Receiver, Sender};

pub struct InferenceRequest {
    pub prompt: String,
    pub code_mode: bool,
}

pub enum InferenceEvent {
    Ready,
    Response(String),
    Failed(String),
}

pub fn start_worker(
    model: RemoteModel,
) -> (Sender<InferenceRequest>, Receiver<InferenceEvent>) {
    let (prompt_tx, prompt_rx) = mpsc::channel::<InferenceRequest>();
    let (event_tx, event_rx) = mpsc::channel::<InferenceEvent>();

    std::thread::spawn(move || {
        let backend = match LlamaBackend::init() {
            Ok(backend) => backend,
            Err(error) => {
                let _ = event_tx.send(InferenceEvent::Failed(format!(
                    "AI runtime could not start: {error}"
                )));
                return;
            }
        };

        let model_params = pin!(LlamaModelParams::default());
        let loaded_model = match LlamaModel::load_from_file(&backend, &model.path, &model_params) {
            Ok(model) => model,
            Err(error) => {
                let _ = event_tx.send(InferenceEvent::Failed(format!(
                    "Could not load model: {error}"
                )));
                return;
            }
        };

        let _keep_model_memory_alive = model;
        let _ = event_tx.send(InferenceEvent::Ready);
        while let Ok(request) = prompt_rx.recv() {
            match generate(&backend, &loaded_model, &request) {
                Ok(response) => {
                    if event_tx.send(InferenceEvent::Response(response)).is_err() {
                        break;
                    }
                }
                Err(error) => {
                    if event_tx
                        .send(InferenceEvent::Failed(error.to_string()))
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
    });

    (prompt_tx, event_rx)
}

fn generate(
    backend: &LlamaBackend,
    model: &LlamaModel,
    request: &InferenceRequest,
) -> Result<String> {
    let system_prompt = if request.code_mode {
        "You are AURA AI Code, an expert programming assistant. Prioritize correct, complete, runnable code. Put code in fenced code blocks with the correct language tag. Explain important decisions briefly after the code. Respect the user's requested language and framework. Never pretend code was executed or tested when it was not. If requirements are unclear, state a reasonable assumption."
    } else {
        "You are AURA AI, a helpful, clear and friendly assistant. Answer accurately, use readable structure, and keep answers focused."
    };
    let prompt = format!(
        "<|im_start|>system\n{system_prompt}\n<|im_end|>\n<|im_start|>user\n{}\n<|im_end|>\n<|im_start|>assistant\n",
        request.prompt
    );
    let tokens = model.vocab().tokenize(prompt.as_bytes(), true, true);
    if tokens.is_empty() {
        return Err(anyhow!("The prompt produced no tokens."));
    }

    let max_context = NonZeroU32::new(2048).context("invalid context size")?;
    let context_params = LlamaContextParams::default()
        .with_n_ctx(Some(max_context))
        .with_n_threads(4)
        .with_n_threads_batch(4);
    let mut context = model
        .new_context(backend, context_params)
        .context("Could not create model context")?;

    if tokens.len() >= context.n_ctx() as usize {
        return Err(anyhow!(
            "This message is too long for the current context window."
        ));
    }

    let mut batch = LlamaBatch::new(2048, 1);
    let last_index = (tokens.len() - 1) as i32;
    for (index, token) in (0_i32..).zip(tokens.into_iter()) {
        batch.add(token, index, &[0], index == last_index)?;
    }
    context.decode(&mut batch).context("Prompt evaluation failed")?;

    let mut sampler = LlamaSampler::chain_simple([LlamaSampler::greedy()]);
    let mut output = String::new();
    let mut current = batch.n_tokens();

    let generation_limit = (current + 384).min(2048);
    while current < generation_limit {
        let token = sampler.sample(&context, batch.n_tokens() - 1);
        sampler.accept(token);
        if model.vocab().is_eog(token) {
            break;
        }

        let piece = model.vocab().token_to_piece(token, true, None);
        output.push_str(&String::from_utf8_lossy(&piece));
        batch.clear();
        batch.add(token, current, &[0], true)?;
        context.decode(&mut batch).context("Token generation failed")?;
        current += 1;
    }

    Ok(output.trim().to_owned())
}
