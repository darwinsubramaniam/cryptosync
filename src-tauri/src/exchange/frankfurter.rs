use std::collections::HashMap;

use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use tracing::instrument;

use crate::currency::Currency;
use super::{ExchangeError, ExchangeProvider, ExchangeRates};

const BASE_URL: &str = "https://api.frankfurter.dev/v1";

/// Exchange rate provider backed by the Frankfurter API (frankfurter.dev).
///
/// Data sourced from the European Central Bank, updated daily around 16:00 CET.
pub struct FrankfurterProvider {
    client: Client,
}

impl FrankfurterProvider {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    /// Build query params shared across rate endpoints.
    fn rate_params(base: &str, symbols: Option<&[&str]>) -> Vec<(&'static str, String)> {
        let mut params = vec![("base", base.to_string())];
        if let Some(syms) = symbols {
            params.push(("symbols", syms.join(",")));
        }
        params
    }
}

impl Default for FrankfurterProvider {
    fn default() -> Self {
        Self::new()
    }
}

// ── API response shapes ──────────────────────────────────────────────

#[derive(Deserialize)]
struct RatesResponse {
    base: String,
    date: String,
    rates: HashMap<String, f64>,
}

// ── Trait implementation ─────────────────────────────────────────────

#[async_trait]
impl ExchangeProvider for FrankfurterProvider {
    #[instrument(skip(self))]
    async fn get_latest_rates(
        &self,
        base: &str,
        symbols: Option<&[&str]>,
    ) -> Result<ExchangeRates, ExchangeError> {
        let url = format!("{BASE_URL}/latest");
        let resp = self
            .client
            .get(&url)
            .query(&Self::rate_params(base, symbols))
            .send()
            .await
            .map_err(|e| ExchangeError::Network(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(ExchangeError::Api(format!(
                "status {} from {url}",
                resp.status()
            )));
        }

        let body: RatesResponse = resp
            .json()
            .await
            .map_err(|e| ExchangeError::Parse(e.to_string()))?;

        Ok(ExchangeRates {
            base: body.base,
            date: body.date,
            rates: body.rates,
        })
    }

    #[instrument(skip(self))]
    async fn get_historical_rates(
        &self,
        base: &str,
        date: &str,
        symbols: Option<&[&str]>,
    ) -> Result<ExchangeRates, ExchangeError> {
        let url = format!("{BASE_URL}/{date}");
        let resp = self
            .client
            .get(&url)
            .query(&Self::rate_params(base, symbols))
            .send()
            .await
            .map_err(|e| ExchangeError::Network(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(ExchangeError::Api(format!(
                "status {} from {url}",
                resp.status()
            )));
        }

        let body: RatesResponse = resp
            .json()
            .await
            .map_err(|e| ExchangeError::Parse(e.to_string()))?;

        Ok(ExchangeRates {
            base: body.base,
            date: body.date,
            rates: body.rates,
        })
    }

    #[instrument(skip(self))]
    async fn get_available_currencies(&self) -> Result<Vec<Currency>, ExchangeError> {
        let url = format!("{BASE_URL}/currencies");
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ExchangeError::Network(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(ExchangeError::Api(format!(
                "status {} from {url}",
                resp.status()
            )));
        }

        let body: HashMap<String, String> = resp
            .json()
            .await
            .map_err(|e| ExchangeError::Parse(e.to_string()))?;

        let mut currencies: Vec<Currency> = body
            .into_iter()
            .map(|(code, name)| Currency { code, name })
            .collect();
        currencies.sort_by(|a, b| a.code.cmp(&b.code));

        Ok(currencies)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_latest_rates() {
        let provider = FrankfurterProvider::new();
        let rates = provider.get_latest_rates("USD", None).await.unwrap();
        assert_eq!(rates.base, "USD");
        assert!(!rates.rates.is_empty());
    }

    #[tokio::test]
    async fn test_get_latest_rates_with_symbols() {
        let provider = FrankfurterProvider::new();
        let rates = provider
            .get_latest_rates("USD", Some(&["EUR", "GBP"]))
            .await
            .unwrap();
        assert_eq!(rates.base, "USD");
        assert!(rates.rates.contains_key("EUR"));
        assert!(rates.rates.contains_key("GBP"));
        assert_eq!(rates.rates.len(), 2);
    }

    #[tokio::test]
    async fn test_get_historical_rates() {
        let provider = FrankfurterProvider::new();
        let rates = provider
            .get_historical_rates("EUR", "2024-01-02", None)
            .await
            .unwrap();
        assert_eq!(rates.base, "EUR");
        assert_eq!(rates.date, "2024-01-02");
        assert!(!rates.rates.is_empty());
    }

    #[tokio::test]
    async fn test_get_available_currencies() {
        let provider = FrankfurterProvider::new();
        let currencies = provider.get_available_currencies().await.unwrap();
        assert!(!currencies.is_empty());
        assert!(currencies.iter().any(|c| c.code == "EUR"));
        let codes: Vec<&str> = currencies.iter().map(|c| c.code.as_str()).collect();
        let mut sorted = codes.clone();
        sorted.sort();
        assert_eq!(codes, sorted);
    }
}
