# AURA

AURA is a shared Kotlin chat interface for native Android and the browser, built with Compose Multiplatform.

## Current scope

This build is intentionally chat UI only:
- No bundled AI model.
- No model download or local inference engine.
- No cloud AI provider connection yet.
- Users can create conversations, send chat messages into the local session, search, rename, archive, unarchive and delete chats.
- Cloud AI and native AI will be added in later phases.

## Platforms

- Android: native APK and Play Store AAB.
- Web: Kotlin/Wasm browser build.
- Both platforms render the same shared Compose UI.

## Android configuration

- compileSdk: 37
- targetSdk: 37
- minSdk: 26
- applicationId: `com.forgem.ai`
- versionName / versionCode: `version.properties`

## Builds

GitHub Actions builds Android APK + AAB and the web distribution together.

APK and AAB are uploaded as individual raw artifacts with archive packaging disabled. No ZIP wrapper and no GitHub Releases are used for the Android outputs.

The release build requires the same Play upload keystore used by CastDoo/StreamForge. Configure these four repository Actions secrets in Forge-M with the exact same values as StreamForge:

- `CASTDOO_PLAY_UPLOAD_KEYSTORE_BASE64`
- `CASTDOO_PLAY_UPLOAD_STORE_PASSWORD`
- `CASTDOO_PLAY_UPLOAD_KEY_ALIAS`
- `CASTDOO_PLAY_UPLOAD_KEY_PASSWORD`

The workflow fails closed if any signing secret is missing. It prints the upload certificate SHA-256 fingerprint (never the keystore or passwords) for comparison on every build.

## Versioning

Edit `version.properties`:
- Increase `VERSION_CODE` for every Play upload.
- Set the user-visible `VERSION_NAME` for the release.

## Build commands

Requires JDK 17, Android SDK 37 and Gradle 9.8.1.

```bash
gradle :androidApp:assembleRelease
gradle :androidApp:bundleRelease
gradle :shared:wasmJsBrowserDistribution
```

## Architecture

- `app/` is the shared Compose Multiplatform module (Android library + Wasm web target).
- `androidApp/` is the native Android application module.
- Shared chat screens, theme and navigation live in `app/src/commonMain`.
- Android entry point lives in `androidApp/src/main`.


## CI output

See the **AURA Android + Web** workflow in GitHub Actions. The workflow first compiles the Android preview and shared website, then builds the signed release APK and AAB together when the shared CastDoo signing secrets are available. Android outputs are raw, non-archived artifacts; no GitHub Release is created.
