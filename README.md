# AURA AI

AURA AI is an Android-first, on-device AI assistant. The app uses a Rust UI and the Rust bindings for llama.cpp to run compatible GGUF models locally.

## What is implemented

- Android NativeActivity entry point and ARM64 package metadata.
- Chat, model catalogue and privacy settings screens.
- Qwen 2.5 1.5B Instruct Q4_K_M model download to app-private storage.
- SHA-256 verification before a model is accepted.
- Local llama.cpp inference worker; prompts are not sent to an AI server.
- A persistent inference worker loads the model once per app session.

## First model

- Model: Qwen2.5-1.5B-Instruct-Q4_K_M.gguf
- Source: https://huggingface.co/bartowski/Qwen2.5-1.5B-Instruct-GGUF
- File size: approximately 986 MB.
- SHA-256: 1adf0b11065d8ad2e8123ea110d1ec956dab4ab038eab665614adba04b6c3370
- Base model license: Apache-2.0. Check the quantized repository terms before redistribution.

The app downloads the model only after the user taps Download. The APK does not bundle model weights.

## Build

GitHub Actions builds an ARM64 APK using Rust, Android NDK and cargo-apk2. Open Actions and select **AURA AI Android APK**.

Local prerequisites: Rust stable, Android SDK/NDK, CMake, Ninja and cargo-apk2.

Build command: cargo apk2 build --target aarch64-linux-android --lib --release

## Privacy

Chat prompts and generated responses are processed on the device. Internet access is requested only for the optional model download and app updates. Model files remain in app-private storage.

## License

The app's own license will be finalized before public release. Third-party runtime and model licenses remain separate.
