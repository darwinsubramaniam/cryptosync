mod currency;
mod db;
mod exchange;
mod settings;

use tauri::Manager;
use tracing::{error, info};
use tracing_subscriber::{EnvFilter, fmt};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("cryptosync=debug,info")),
        )
        .init();

    info!("Starting CryptoSync");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;

            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| e.to_string())?;

            rt.block_on(async {
                db::init(app_data_dir).await.map_err(|e| {
                    error!("Database initialization failed: {e}");
                    e.to_string()
                })?;

                settings::init().await.map_err(|e| {
                    error!("Settings initialization failed: {e}");
                    e.to_string()
                })?;

                let exchange_provider = exchange::frankfurter::FrankfurterProvider::new();
                currency::init(&exchange_provider).await.map_err(|e| {
                    error!("Currency initialization failed: {e}");
                    e.to_string()
                })?;

                Ok::<_, String>(())
            })?;

            // Keep the runtime alive for the app's lifetime
            std::mem::forget(rt);

            info!("CryptoSync initialized successfully");

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            settings::get_settings,
            settings::update_settings,
            currency::get_currencies
        ])
        .run(tauri::generate_context!())
        .expect("error while running crypto sync application");
}
