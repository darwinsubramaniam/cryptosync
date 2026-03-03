use serde::{Deserialize, Serialize};
use surrealdb::types::SurrealValue;
use tracing::{debug, info, instrument};
use crate::db;

#[derive(Debug, Clone, Serialize, Deserialize, SurrealValue)]
pub struct UserSettings {
    pub theme: String,
    pub default_fiat_currency: String,
    pub language: String,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            default_fiat_currency: "USD".to_string(),
            language: "en".to_string(),
        }
    }
}

/// Define the user_settings table and seed default record.
#[instrument(skip_all)]
pub async fn init() -> surrealdb::Result<()> {
    let db = db::get();

    db.query(
        "DEFINE TABLE IF NOT EXISTS user_settings SCHEMAFULL;
         DEFINE FIELD IF NOT EXISTS theme ON user_settings TYPE string DEFAULT 'system';
         DEFINE FIELD IF NOT EXISTS default_fiat_currency ON user_settings TYPE string DEFAULT 'USD';
         DEFINE FIELD IF NOT EXISTS language ON user_settings TYPE string DEFAULT 'en';"
    ).await?.check()?;

    info!("user_settings table defined");

    // Seed default record if it doesn't exist
    db.query(
        "CREATE user_settings:default SET
            theme = 'system',
            default_fiat_currency = 'USD',
            language = 'en'
        "
    ).await?.check().ok(); // Ignore error if record already exists

    Ok(())
}

#[tauri::command]
#[instrument(skip_all)]
pub async fn get_settings() -> Result<UserSettings, String> {
    debug!("Fetching user settings");
    let db = db::get();
    let mut result = db
        .query("SELECT * FROM user_settings:default")
        .await
        .map_err(|e| e.to_string())?;

    let record: Option<UserSettings> = result.take(0).map_err(|e| e.to_string())?;
    Ok(record.unwrap_or_default())
}

#[tauri::command]
#[instrument(skip_all)]
pub async fn update_settings(settings: UserSettings) -> Result<UserSettings, String> {
    info!("Updating user settings");
    let db = db::get();
    let mut result = db
        .query("UPSERT user_settings:default CONTENT $settings")
        .bind(("settings", settings))
        .await
        .map_err(|e| e.to_string())?;

    let updated: Option<UserSettings> = result.take(0).map_err(|e| e.to_string())?;
    updated.ok_or_else(|| "Failed to update settings".to_string())
}
