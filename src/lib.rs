#![deny(unsafe_op_in_unsafe_fn)]

mod app;
mod models;

pub const APP_NAME: &str = "AURA AI";
pub const APPLICATION_ID: &str = "com.aura.offlineai";

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    log::info!("Starting AURA AI");

    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_creation_context| Ok(Box::new(app::AuraApp::default()))),
    ) {
        log::error!("AURA AI exited with error: {error}");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn application_identity_is_aura_ai() {
        assert_eq!(super::APP_NAME, "AURA AI");
        assert_eq!(super::APPLICATION_ID, "com.aura.offlineai");
    }
}
