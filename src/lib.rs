#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code)]

//! Native Rust migration of the existing CastDoo Android client.
//! Route IDs, scene JSON and visual tokens are ported from StreamForge's production sources.

pub mod app;
pub mod auth;
pub mod chat;
pub mod chat_crypto;
pub mod design_tokens;
pub mod motion;
pub mod navigation;
pub mod routes;
pub mod scene;
pub mod stream_config;
pub mod stream_engine;
pub mod session;

pub const TEMP_APP_NAME: &str = "CastDoo";
pub const TEMP_APPLICATION_ID: &str = "com.forgem.native";

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    log::info!("Starting CastDoo Rust migration client");
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    if let Err(error) = eframe::run_native(
        "CastDoo",
        options,
        Box::new(|_creation_context| Ok(Box::new(crate::app::CastDooApp::default()))),
    ) {
        log::error!("CastDoo native UI exited with error: {error}");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn temporary_identity_is_not_final_play_store_package() {
        assert_ne!(super::TEMP_APPLICATION_ID, "com.castdoo.app");
    }
}
