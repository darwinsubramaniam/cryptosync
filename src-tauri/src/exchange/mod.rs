pub mod frankfurter;

use std::collections::HashMap;
use std::fmt;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::currency::Currency;

/// Exchange rates for a base currency on a given date.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExchangeRates {
    pub base: String,
    pub date: String,
    pub rates: HashMap<String, f64>,
}

/// Errors that can occur when interacting with an exchange rate provider.
#[derive(Debug)]
pub enum ExchangeError {
    /// HTTP or connectivity failure.
    Network(String),
    /// Failed to parse the provider's response.
    Parse(String),
    /// The provider returned a non-success status or error payload.
    Api(String),
}

impl fmt::Display for ExchangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExchangeError::Network(msg) => write!(f, "network error: {msg}"),
            ExchangeError::Parse(msg) => write!(f, "parse error: {msg}"),
            ExchangeError::Api(msg) => write!(f, "api error: {msg}"),
        }
    }
}

impl std::error::Error for ExchangeError {}

/// Trait for fetching fiat exchange rates from an external provider.
///
/// Implement this trait to add a new exchange rate source (e.g. Frankfurter,
/// Open Exchange Rates, Fixer, etc.).
#[async_trait]
pub trait ExchangeProvider: Send + Sync {
    /// Fetch the latest exchange rates for `base` currency.
    ///
    /// If `symbols` is provided, only those target currencies are returned.
    async fn get_latest_rates(
        &self,
        base: &str,
        symbols: Option<&[&str]>,
    ) -> Result<ExchangeRates, ExchangeError>;

    /// Fetch historical exchange rates for `base` on a specific `date` (YYYY-MM-DD).
    ///
    /// If `symbols` is provided, only those target currencies are returned.
    async fn get_historical_rates(
        &self,
        base: &str,
        date: &str,
        symbols: Option<&[&str]>,
    ) -> Result<ExchangeRates, ExchangeError>;

    /// List all currencies supported by this provider.
    async fn get_available_currencies(&self) -> Result<Vec<Currency>, ExchangeError>;
}
