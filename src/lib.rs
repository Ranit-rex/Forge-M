#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code)]

//! Rust-only CastDoo rewrite foundation.
//!
//! Android-specific runtime code is compiled only for Android targets;
//! platform-independent state and motion logic remain host-testable.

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
            android_logger::Config::default().with_max_level(log::LevelFilter::Info),
        );
    });

    log::info!("Forge M Rust runtime started");
    let mut running = true;
    while running {
        app.poll_events(Some(Duration::from_millis(250)), |event| {
            if let PollEvent::Main(main_event) = event {
                log::info!("Android lifecycle: {main_event:?}");
                if matches!(main_event, MainEvent::Destroy) {
                    running = false;
                }
            }
        });
    }
    log::info!("Forge M Rust runtime stopped cleanly");
}

#[cfg(test)]
mod tests {
    #[test]
    fn temporary_identity_is_not_castdoo_package() {
        assert_ne!(super::TEMP_APPLICATION_ID, "com.castdoo.app");
    }
}
