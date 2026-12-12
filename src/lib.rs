#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code)]

//! CastDoo's Android client, implemented in Rust.

pub mod app;
pub mod motion;
pub mod navigation;
pub mod session;

pub const TEMP_APP_NAME: &str = "CastDoo";
pub const TEMP_APPLICATION_ID: &str = "com.forgem.native";

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    log::info!("Starting CastDoo native Rust UI");
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    if let Err(error) = eframe::run_native(
        "CastDoo",
        options,
        Box::new(|_creation_context| Ok(Box::new(crate::app::CastDooApp::default()))),
    ) {
        log::error!("CastDoo UI exited with error: {error}");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn temporary_identity_is_not_castdoo_package() {
        assert_ne!(super::TEMP_APPLICATION_ID, "com.castdoo.app");
    }
}
