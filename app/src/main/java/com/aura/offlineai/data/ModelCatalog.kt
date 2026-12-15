package com.aura.offlineai.data

data class LocalModel(val id:String,val name:String,val family:String,val publisher:String,val size:String,val sizeBytes:Long,val quant:String,val url:String?,val logoUrl:String,val description:String,val mobileReady:Boolean=true) {
    val fileName:String get() = "$id.gguf"
}
object ModelCatalog {
    val models = listOf(
        LocalModel("qwen25-05b","Qwen 2.5 0.5B Instruct","Qwen","Qwen","≈ 400 MB",400_000_000,"Q4_K_M","https://aura-models-cdn.castdoo-dc.workers.dev/models/qwen-0.5b-q4km.gguf","https://huggingface.co/Qwen.png","Smallest starter model. Good for testing on-device chat."),
        LocalModel("lfm25-12b","LFM 2.5 1.2B Instruct","LFM","Liquid AI","731 MB",731_000_000,"Q4_K_M","https://huggingface.co/LiquidAI/LFM2.5-1.2B-Instruct-GGUF/resolve/main/LFM2.5-1.2B-Instruct-Q4_K_M.gguf","https://huggingface.co/LiquidAI.png","Compact model designed for efficient local inference."),
        LocalModel("gemma3-1b","Gemma 3 1B IT","Gemma","Google","806 MB",806_000_000,"Q4_K_M","https://huggingface.co/tensorblock/google_gemma-3-1b-it-GGUF/resolve/main/gemma-3-1b-it-Q4_K_M.gguf","https://cdn.simpleicons.org/google/4285F4","Compact instruction model from Google."),
        LocalModel("llama32-1b","Llama 3.2 1B Instruct","Llama","Meta","808 MB",808_000_000,"Q4_K_M","https://huggingface.co/tensorblock/Llama3.2-1B-Instruct-GGUF/resolve/main/Llama3.2-1B-Instruct-Q4_K_M.gguf","https://cdn.simpleicons.org/meta/0668E1","Small general-purpose model from Meta."),
        LocalModel("deepseek-r1-15b","DeepSeek R1 Distill Qwen 1.5B","DeepSeek","DeepSeek","1.12 GB",1_117_000_000,"Q4_K_M","https://huggingface.co/tensorblock/DeepSeek-R1-Distill-Qwen-1.5B-GGUF/resolve/main/DeepSeek-R1-Distill-Qwen-1.5B-Q4_K_M.gguf","https://cdn.simpleicons.org/deepseek/5786FE","Reasoning-focused distilled model; heavier than the starter."),
        LocalModel("hermes3-3b","Hermes 3 Llama 3.2 3B","Hermes","Nous Research","2.02 GB",2_019_000_000,"Q4_K_M","https://huggingface.co/tensorblock/Hermes-3-Llama-3.2-3B-GGUF/resolve/main/Hermes-3-Llama-3.2-3B-Q4_K_M.gguf","https://huggingface.co/NousResearch.png","Chat-tuned Hermes model based on Llama 3.2."),
        LocalModel("phi35-38b","Phi 3.5 Mini Instruct","Phi","Microsoft","2.32 GB",2_320_000_000,"Q4_K_M","https://huggingface.co/ss-lab/Phi-3.5-mini-instruct-GGUF/resolve/main/phi-3.5-mini-instruct-Q4_K_M.gguf","https://cdn.simpleicons.org/microsoft/5E5E5E","Compact 3.8B model; needs substantial free RAM."),
        LocalModel("mistral7b-v03","Mistral 7B Instruct v0.3","Mistral","Mistral AI","4.37 GB",4_370_000_000,"Q4_K_M","https://huggingface.co/bartowski/Mistral-7B-Instruct-v0.3-GGUF/resolve/main/Mistral-7B-Instruct-v0.3-Q4_K_M.gguf","https://cdn.simpleicons.org/mistralai/FA520F","Larger model; only try on devices with ample RAM and storage."),
        LocalModel("nemotron30b","Nemotron 3 Nano 30B A3B","Nemotron","NVIDIA","22.4 GB",22_400_000_000,"Q4_K_M","https://huggingface.co/ggml-org/NVIDIA-Nemotron-3-Nano-30B-A3B-GGUF/resolve/main/NVIDIA-Nemotron-3-Nano-30B-A3B-Q4_K_M.gguf","https://cdn.simpleicons.org/nvidia/76B900","Desktop-class size. Not recommended for Android phones.",false),
        LocalModel("glm47-flash","GLM 4.7 Flash","GLM","Z.ai","Very large",0,"GGUF varies",null,"https://huggingface.co/THUDM.png","No phone-sized quant validated for this catalogue yet.",false),
        LocalModel("qwen3-next","Qwen3-Next 80B A3B","Next","Qwen","Very large",0,"GGUF varies",null,"https://huggingface.co/Qwen.png","The identified Next model is far beyond typical phone memory.",false),
        LocalModel("zeta-unknown","Zeta","Zeta","Unconfirmed","—",0,"—",null,"https://huggingface.co/huggingface.png","Several projects use this name. Exact model required.",false),
        LocalModel("supernova-unknown","Supernova","Supernova","Unconfirmed","—",0,"—",null,"https://huggingface.co/huggingface.png","Exact model is unclear; no download link added.",false),
        LocalModel("jan-app","Jan","Jan","Jan","—",0,"App","https://jan.ai/favicon.ico","https://jan.ai","Jan is an AI desktop app, not a GGUF model family.",false),
        LocalModel("chatgpt-cloud","ChatGPT","ChatGPT","OpenAI","—",0,"Cloud","https://chatgpt.com","https://cdn.simpleicons.org/openai/FFFFFF","ChatGPT is a hosted product; OpenAI does not publish downloadable ChatGPT GGUF weights.",false)
    )
}
