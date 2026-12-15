# AURA AI

AURA AI is an Android-first, on-device AI assistant. The product is designed around local model inference: once a compatible model is installed, conversations should run on the phone without sending prompts to a cloud AI service.

## Current milestone

This commit replaces the previous Forge M / CastDoo prototype with a clean AURA AI application shell. It includes the initial mobile navigation, chat empty state, model catalogue and settings screen. The actual GGUF inference runtime and model download/storage pipeline are the next implementation milestone; chat generation is not wired up yet.

## Planned model catalogue

- Qwen2.5 1.5B Instruct (GGUF, Q4_K_M): initial recommended model.
- Gemma 3 1B Instruct (GGUF): lightweight alternative.
- Llama 3.2 3B Instruct (GGUF): higher memory option.

Models will be downloaded separately from the APK. Exact file size and device requirements depend on quantization and context length. Model licenses and redistribution terms must be checked per model before release.

## Build

The GitHub Actions workflow builds an ARM64 Android APK with Rust and cargo-apk. Run the **AURA AI Android APK** workflow from the Actions tab.

## Privacy target

- No account required for local chat.
- No remote inference API.
- Model files and chat history remain in app-private storage.
- Network access should only be used for optional model downloads and app updates.

## License

Application source licensing will be finalized before public release. Third-party model licenses remain separate.
