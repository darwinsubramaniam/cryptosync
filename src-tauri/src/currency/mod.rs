use serde::{Deserialize, Serialize};
use surrealdb::types::SurrealValue;
use tracing::{debug, info, instrument};

use crate::db;
use crate::exchange::ExchangeProvider;

/// A currency with its code and human-readable name.
#[derive(Debug, Clone, Serialize, Deserialize, SurrealValue)]
pub struct Currency {
    pub code: String,
    pub name: String,
}

/// Define the `currency` table and seed it with available currencies from the provider.
#[instrument(skip_all)]
pub async fn init(provider: &dyn ExchangeProvider) -> Result<(), String> {
    let db = db::get();

    db.query(
        "DEFINE TABLE IF NOT EXISTS currency SCHEMAFULL;
         DEFINE FIELD IF NOT EXISTS code ON currency TYPE string;
         DEFINE FIELD IF NOT EXISTS name ON currency TYPE string;"
    )
    .await
    .map_err(|e| e.to_string())?
    .check()
    .map_err(|e| e.to_string())?;

    info!("currency table defined");

    let currencies = provider
        .get_available_currencies()
        .await
        .map_err(|e| e.to_string())?;

    for currency in &currencies {
        db.query("CREATE currency SET code = $code, name = $name")
            .bind(("code", currency.code.clone()))
            .bind(("name", currency.name.clone()))
            .await
            .map_err(|e| e.to_string())?
            .check()
            .ok(); // Ignore if already exists
    }

    info!("Seeded {} currencies into currency table", currencies.len());

    Ok(())
}

#[tauri::command]
#[instrument(skip_all)]
pub async fn get_currencies() -> Result<Vec<Currency>, String> {
    debug!("Fetching currencies");
    let db = db::get();
    let mut result = db
        .query("SELECT code, name FROM currency ORDER BY code ASC")
        .await
        .map_err(|e| e.to_string())?;

    let currencies: Vec<Currency> = result.take(0).map_err(|e| e.to_string())?;
    Ok(currencies)
}
