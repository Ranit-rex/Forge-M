# AURA AI

AURA is a native Android AI chat app built with **Kotlin, Jetpack Compose and C++ llama.cpp**. It is not a Rust/egui app.

## Product

- Native Compose chat UI inspired by modern AI assistants and CastDoo's Playovia AI page.
- Chat bubbles, copy action, chat history, keyboard-aware composer, model picker and model library.
- GGUF models download only after the user chooses them.
- Downloads are stored in the app-private `files/models` directory and validated before installation.
- Compatible models run locally with llama.cpp; prompts are not sent to an AURA cloud inference API.
- Provider/family logo artwork is displayed in the model library.

## Model catalogue

The catalogue includes phone-sized GGUF options for Qwen, Liquid AI LFM, Gemma, Llama, DeepSeek, Hermes, Phi and Mistral. Nemotron is listed but its current 22.4 GB quant is marked desktop-sized. GLM, Qwen3-Next, Zeta and Supernova are not offered as phone downloads until a compatible model and quantization can be verified. Jan is an app, and ChatGPT is a hosted product rather than a downloadable GGUF model.

Model sizes are approximate and device performance depends on RAM, chipset, thermal limits and context length. The user chooses and downloads one model at a time; model weights are not bundled into the APK.

## Build

GitHub Actions builds the ARM64 APK. The workflow checks out the official `ggml-org/llama.cpp` source into `third_party/llama.cpp`, then builds the Kotlin Android app and its C++ JNI runtime.

Local prerequisites: JDK 17, Android SDK/NDK 29, CMake 3.31.6 and Gradle 8.13.

## Privacy

Chat prompts and generated responses are processed on the device after a compatible model is installed. Internet is needed to fetch model files. Downloaded GGUF files and chat history remain in app-private storage.

## Third-party software and model licences

The native runtime is based on llama.cpp. Every model has its own licence and terms; check the model card before use or redistribution. Brand marks belong to their respective owners.
