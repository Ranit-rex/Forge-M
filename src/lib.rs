mod models;

#[cfg(target_os = "android")]
mod app;
#[cfg(target_os = "android")]
mod download;
#[cfg(target_os = "android")]
mod inference;

pub const APP_NAME: &str = "AURA AI";
pub const APPLICATION_ID: &str = "com.aura.offlineai";

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    log::info!("Starting AURA AI");

    let data_dir = app
        .internal_data_path()
        .unwrap_or_else(|| std::path::PathBuf::from("."));

    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |_creation_context| {
            Ok(Box::new(app::AuraApp::new(data_dir.clone())))
        }),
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

    #[test]
    fn qwen_model_catalogue_is_available() {
        assert_eq!(super::models::MODELS[0].name, "Qwen 2.5 0.5B");
        assert!(super::models::MODELS[0].recommended);
    }
}
