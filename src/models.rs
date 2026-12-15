#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelId {
    Qwen15B,
    Gemma1B,
    Llama3B,
}

#[derive(Clone, Copy, Debug)]
pub struct ModelSpec {
    pub id: ModelId,
    pub name: &'static str,
    pub family: &'static str,
    pub size: &'static str,
    pub description: &'static str,
    pub recommended: bool,
}

pub const MODELS: [ModelSpec; 3] = [
    ModelSpec {
        id: ModelId::Qwen15B,
        name: "Qwen 2.5 1.5B",
        family: "Instruct · GGUF Q4_K_M",
        size: "About 1 GB",
        description: "A balanced first model for everyday questions and multilingual chat.",
        recommended: true,
    },
    ModelSpec {
        id: ModelId::Gemma1B,
        name: "Gemma 3 1B",
        family: "Instruct · GGUF quantized",
        size: "About 700–800 MB",
        description: "A smaller option for phones with limited memory.",
        recommended: false,
    },
    ModelSpec {
        id: ModelId::Llama3B,
        name: "Llama 3.2 3B",
        family: "Instruct · GGUF Q4",
        size: "About 2 GB",
        description: "A larger option that needs more available RAM.",
        recommended: false,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_has_one_recommended_model() {
        assert_eq!(MODELS.iter().filter(|model| model.recommended).count(), 1);
        assert_eq!(MODELS[0].id, ModelId::Qwen15B);
    }
}
