#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelId { Qwen05B, Gemma1B, Llama3B }

#[derive(Clone, Copy, Debug)]
pub struct ModelSpec {
    pub id: ModelId,
    pub name: &'static str,
    pub family: &'static str,
    pub size: &'static str,
    pub description: &'static str,
    pub recommended: bool,
    pub filename: Option<&'static str>,
    pub download_url: Option<&'static str>,
    pub sha256: Option<&'static str>,
}

pub const MODELS: [ModelSpec; 3] = [
    ModelSpec {
        id: ModelId::Qwen05B,
        name: "Qwen 2.5 0.5B",
        family: "Instruct · GGUF Q4_K_M",
        size: "400 MB · temporary RAM",
        description: "Compact multilingual assistant. Loaded into temporary RAM; no model file is saved on the phone.",
        recommended: true,
        filename: None,
        download_url: Some("https://aura-models-cdn.castdoo-dc.workers.dev/models/qwen-0.5b-q4km.gguf"),
        sha256: None,
    },
    ModelSpec {
        id: ModelId::Gemma1B,
        name: "Gemma 3 1B",
        family: "Instruct · GGUF",
        size: "Model download coming next",
        description: "A compact alternative for devices with less available memory.",
        recommended: false,
        filename: None,
        download_url: None,
        sha256: None,
    },
    ModelSpec {
        id: ModelId::Llama3B,
        name: "Llama 3.2 3B",
        family: "Instruct · GGUF",
        size: "Model download coming next",
        description: "A larger model option for phones with more memory.",
        recommended: false,
        filename: None,
        download_url: None,
        sha256: None,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_qwen_is_available_in_first_release() {
        assert!(MODELS[0].download_url.is_some());
        assert!(MODELS[0].sha256.is_none());
        assert!(MODELS[1..].iter().all(|model| model.download_url.is_none()));
    }
}
