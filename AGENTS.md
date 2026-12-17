# AURA project instructions

## Product scope
AURA is currently a chat-interface-only product. Do not add AI provider calls, native model downloads, model files, llama.cpp, inference engines, or AI credentials until explicitly requested. Cloud AI and native AI are future phases.

## Shared UI architecture
- Put all reusable screens, theme, chat composer, message bubbles, chat history and navigation in `app/src/commonMain`.
- `app/` is the KMP shared module; `androidApp/` is only the native Android shell.
- The browser and Android app must render the same shared Compose components.
- Platform-specific code is limited to app entry points and system integration.

## Android build requirements
- compileSdk 37
- targetSdk 37
- minSdk 26
- applicationId `com.forgem.ai`
- JDK 17
- Gradle 9.8.1
- Keep the CastDoo/StreamForge Play upload keystore for every release build. Never generate a new signing key.
- Build APK and AAB in the same workflow run, signed with the same upload key.
- Upload APK and AAB as raw artifacts with archive packaging disabled. Do not create GitHub Releases.

## Design direction
Follow the user's requested AI Design Skills reference: https://github.com/elayadesign/ai-design-skills.
Use a restrained black/white interface with black as default, user-selectable light mode, flat neutral surfaces, consistent spacing and radius tokens, accessible contrast, and mobile-first responsive layout.
Avoid gradients, loud accent colors, unnecessary dashboard cards, and decorative UI.
Every visible control must work. Archive/unarchive, rename, delete, search, new chat, theme toggle, composer send and keyboard-safe positioning must remain functional.

## Versioning
Read versionName and versionCode from `version.properties`. Increase versionCode for every Play upload.
