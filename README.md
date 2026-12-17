# Forge AI

A shared AI chat client for native Android and the browser, built with Kotlin and Compose Multiplatform.

## Targets

- Android: native APK/AAB using the shared Compose UI.
- Web: Kotlin/Wasm browser build using the same Compose screens and components.

## Current foundation

- Black and white light/dark themes with an in-app toggle.
- Responsive chat layout: compact mobile navigation and a desktop history sidebar.
- New chat, search, recent conversations, rename, archive/delete controls.
- Chat message bubbles and a keyboard-aware composer.
- Copy response action.
- Model selector UI for local and hosted provider routes.

## Important current limitations

This is the first UI foundation, not a complete AI service yet. Provider authentication, streaming generation, local llama.cpp inference, durable chat storage/sync, file uploads, share intents, and real archive storage still need implementation. The current composer records messages in the running app session and shows a setup notice instead of pretending an AI response was generated.

The operating system/browser still owns the actual keyboard and IME. The app shares the composer, input styling, send behavior, and keyboard-safe positioning, but cannot force Android's system keyboard and every browser keyboard to render identically.

## Build

Requires JDK 17 and Android SDK 36.

```bash
gradle :app:assembleDebug
gradle :app:wasmJsBrowserDistribution
```

Android output: `app/build/outputs/apk/debug/app-debug.apk`

Web output: `app/build/dist/wasmJs/productionExecutable`

## Architecture

`commonMain` owns the shared UI and chat presentation. `androidMain` provides the native Android activity. `wasmJsMain` starts the same Compose UI in the browser. Platform-specific AI engines and storage should be connected behind shared interfaces rather than creating separate chat screens.
