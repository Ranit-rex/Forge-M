# Forge M — CastDoo Rust Rewrite

This repository is the isolated implementation workspace for the Rust-only Android rewrite.

## Safety boundaries
- The source-of-truth project is `Ranit-rex/StreamForge`; it is read-only reference material.
- This repository is the only destination for rewrite work.
- No files, branches, workflows, secrets, or releases in StreamForge are modified.
- The existing CastDoo package remains untouched. This project uses a temporary application ID until an explicit final identity change.

## Implementation contract
- Application and UI code: Rust only. No Kotlin or Java source.
- Android integration: Rust crates / NDK interfaces.
- One universal APK artifact per release workflow.
- Release optimization: Rust LTO, codegen-unit reduction, symbol stripping, Android native linking. R8 is not applicable to Rust binaries and will not be added as a fake optimization step.
- Native Android capabilities (screen capture, camera, microphone, notifications, billing, Firebase/Supabase, WebRTC and streaming) must be reimplemented and tested individually; they are not assumed to work merely because a shell APK builds.

## Status
Initial isolated repository created. The complete CastDoo feature migration and device validation are not yet complete.
