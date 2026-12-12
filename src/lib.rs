#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code)]

//! Rust-only CastDoo rewrite foundation.
//!
//! The Android entry point uses the OS-provided NativeActivity. No app-owned
//! Kotlin or Java source is used. Platform services are being introduced behind
//! Rust interfaces so state and interaction logic remain unit-testable.

pub mod motion;
pub mod navigation;
pub mod session;

pub const TEMP_APP_NAME: &str = "Forge M";
pub const TEMP_APPLICATION_ID: &str = "com.forgem.native";

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use android_activity::{MainEvent, PollEvent};
    use std::{sync::OnceLock, time::Duration};

    static LOGGER: OnceLock<()> = OnceLock::new();
    LOGGER.get_or_init(|| {
        android_logger::init_once(
            android_logger::Config::default().with_min_level(log::Level::Info),
        );
    });

    log::info!("Forge M Rust runtime started");
    loop {
        app.poll_events(Some(Duration::from_millis(250)), |event| {
            if let PollEvent::Main(main_event) = event {
                log::info!("Android lifecycle: {main_event:?}");
                if matches!(main_event, MainEvent::Destroy) {
                    return;
                }
            }
        });
        // NativeActivity lifecycle and input are handled on this Rust thread.
        // Rendering and Android service adapters are added in subsequent stages.
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn temporary_identity_is_not_castdoo_package() {
        assert_ne!(super::TEMP_APPLICATION_ID, "com.castdoo.app");
    }
}
