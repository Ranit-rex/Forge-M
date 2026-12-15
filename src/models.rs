#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelId { Qwen15B, Gemma1B, Llama3B }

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
        id: ModelId::Qwen15B,
        name: "Qwen 2.5 1.5B",
        family: "Instruct · GGUF Q4_K_M",
        size: "986 MB",
        description: "Balanced everyday assistant with multilingual chat support.",
        recommended: true,
        filename: Some("Qwen2.5-1.5B-Instruct-Q4_K_M.gguf"),
        download_url: Some("https://huggingface.co/bartowski/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/Qwen2.5-1.5B-Instruct-Q4_K_M.gguf"),
        sha256: Some("1adf0b11065d8ad2e8123ea110d1ec956dab4ab038eab665614adba04b6c3370"),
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
    fn only_qwen_is_downloadable_in_first_release() {
        assert!(MODELS[0].download_url.is_some());
        assert!(MODELS[0].sha256.is_some());
        assert!(MODELS[1..].iter().all(|model| model.download_url.is_none()));
    }
}
