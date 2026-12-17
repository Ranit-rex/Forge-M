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
- For current AURA preview builds, use temporary debug signing only; do not reuse CastDoo/StreamForge signing credentials. A real Play upload key will be configured separately when the user requests a Play release.
- Build APK and AAB in the same workflow run. Upload raw artifacts; do not create GitHub Releases.
- Upload APK and AAB as raw artifacts with archive packaging disabled. Do not create GitHub Releases.

## Design direction
Follow the user's requested AI Design Skills reference: https://github.com/elayadesign/ai-design-skills.
Use a restrained black/white interface with black as default, user-selectable light mode, flat neutral surfaces, consistent spacing and radius tokens, accessible contrast, and mobile-first responsive layout.
Avoid gradients, loud accent colors, unnecessary dashboard cards, and decorative UI.
Every visible control must work. Archive/unarchive, rename, delete, search, new chat, theme toggle, composer send and keyboard-safe positioning must remain functional.

## Versioning
Read versionName and versionCode from `version.properties`. Increase versionCode for every Play upload.


## Full ChatGPT-style screen map
Follow `DESIGN_SYSTEM.md` for the complete screen-by-screen layout, navigation, settings information architecture, accessibility, and phase gates. Implement only real actions. Hide unavailable destinations and controls rather than presenting decorative or fake functionality. In particular, no model selector, public share, temporary chat, attachment, voice, GPT directory, memory, connected-app or account-deletion controls until their backing feature exists.
