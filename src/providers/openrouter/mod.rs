// SPDX-License-Identifier: MPL-2.0

pub mod account;
pub mod login;
pub mod opencode;
pub mod storage;

use crate::config::{Config, ManagedOpenRouterAccountConfig};
use crate::error::OpenRouterError;
use crate::model::{
    ProviderCost, ProviderId, ProviderIdentity, UsageHeadline, UsageSnapshot, UsageWindow,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;

pub use storage::load_api_key;

const OPENROUTER_CREDITS_URL: &str = "https://openrouter.ai/api/v1/credits";
const OPENROUTER_KEY_URL: &str = "https://openrouter.ai/api/v1/key";
const OPENROUTER_API_KEY_ENV: &str = "OPENROUTER_API_KEY";

#[derive(Debug, Deserialize)]
struct OpenRouterCreditsResponse {
    data: Option<OpenRouterCredits>,
    error: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct OpenRouterCredits {
    total_credits: Option<f64>,
    total_usage: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct OpenRouterKeyResponse {
    data: Option<OpenRouterKey>,
    error: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct OpenRouterKey {
    limit: Option<f64>,
    usage: Option<f64>,
}

pub fn sync_managed_accounts(config: &mut Config) -> bool {
    let original_len = config.openrouter_managed_accounts.len();
    config.openrouter_managed_accounts.retain(|account| {
        account.api_key_source.starts_with("env:") || !account.api_key_source.is_empty()
    });
    config.openrouter_managed_accounts.len() != original_len
}

pub async fn fetch(
    client: &reqwest::Client,
    account: &ManagedOpenRouterAccountConfig,
) -> Result<UsageSnapshot, OpenRouterError> {
    let api_key = load_api_key(&account.id)
        .ok()
        .filter(|key| !key.is_empty())
        .or_else(|| std::env::var(OPENROUTER_API_KEY_ENV).ok())
        .filter(|key| !key.is_empty())
        .ok_or(OpenRouterError::LoginRequired)?;

    if let Ok(snapshot) = fetch_credits(client, &api_key).await {
        return Ok(snapshot);
    }

    let response = client
        .get(OPENROUTER_KEY_URL)
        .header(reqwest::header::ACCEPT, "application/json")
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(OpenRouterError::UsageRequest)?;

    match response.status() {
        reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => {
            return Err(OpenRouterError::LoginRequired);
        }
        reqwest::StatusCode::TOO_MANY_REQUESTS => {
            let retry_after_secs = response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok());
            return Err(OpenRouterError::RateLimited { retry_after_secs });
        }
        status if status.is_server_error() => {
            return Err(OpenRouterError::UsageHttp {
                status: status.as_u16(),
            });
        }
        _ => {}
    }

    let response = response
        .error_for_status()
        .map_err(OpenRouterError::UsageEndpoint)?;
    let body = response
        .text()
        .await
        .map_err(OpenRouterError::UsageEndpoint)?;
    parse_key(&body, Utc::now())
}

async fn fetch_credits(
    client: &reqwest::Client,
    api_key: &str,
) -> Result<UsageSnapshot, OpenRouterError> {
    let response = client
        .get(OPENROUTER_CREDITS_URL)
        .header(reqwest::header::ACCEPT, "application/json")
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(OpenRouterError::UsageRequest)?;

    if !response.status().is_success() {
        return Err(OpenRouterError::NoUsageData);
    }

    let body = response
        .text()
        .await
        .map_err(OpenRouterError::UsageEndpoint)?;
    parse(&body, Utc::now())
}

pub fn parse(body: &str, updated_at: DateTime<Utc>) -> Result<UsageSnapshot, OpenRouterError> {
    let response: OpenRouterCreditsResponse =
        serde_json::from_str(body).map_err(OpenRouterError::DecodeUsage)?;
    if let Some(error) = response.error {
        return Err(OpenRouterError::ApiError {
            message: error.to_string(),
        });
    }
    let data = response.data.ok_or(OpenRouterError::NoUsageData)?;
    let total_credits = data.total_credits.ok_or(OpenRouterError::NoUsageData)?;
    let total_usage = data.total_usage.ok_or(OpenRouterError::NoUsageData)?;
    let used_percent = if total_credits <= 0.0 {
        0.0
    } else {
        (total_usage / total_credits * 100.0).clamp(0.0, 100.0) as f32
    };
    let provider_cost = if total_credits > 0.0 {
        Some(ProviderCost {
            used: total_usage,
            limit: Some(total_credits),
            units: "USD".to_string(),
        })
    } else {
        None
    };
    Ok(snapshot(used_percent, provider_cost, updated_at))
}

pub fn parse_key(body: &str, updated_at: DateTime<Utc>) -> Result<UsageSnapshot, OpenRouterError> {
    let response: OpenRouterKeyResponse =
        serde_json::from_str(body).map_err(OpenRouterError::DecodeUsage)?;
    if let Some(error) = response.error {
        return Err(OpenRouterError::ApiError {
            message: error.to_string(),
        });
    }
    let data = response.data.ok_or(OpenRouterError::NoUsageData)?;
    let limit = data.limit.ok_or(OpenRouterError::NoUsageData)?;
    if limit <= 0.0 {
        return Err(OpenRouterError::NoUsageData);
    }
    let usage = data.usage.ok_or(OpenRouterError::NoUsageData)?;
    let used_percent = (usage / limit * 100.0).clamp(0.0, 100.0) as f32;
    let provider_cost = ProviderCost {
        used: usage,
        limit: Some(limit),
        units: "USD".to_string(),
    };
    Ok(snapshot(used_percent, Some(provider_cost), updated_at))
}

fn snapshot(
    used_percent: f32,
    provider_cost: Option<ProviderCost>,
    updated_at: DateTime<Utc>,
) -> UsageSnapshot {
    UsageSnapshot {
        provider: ProviderId::OpenRouter,
        source: "API Key".to_string(),
        updated_at,
        headline: UsageHeadline(0),
        windows: vec![UsageWindow {
            label: "Credits".to_string(),
            used_percent,
            reset_at: None,
            window_seconds: None,
            reset_description: None,
            group: None,
        }],
        provider_cost,
        extra_usage: None,
        identity: ProviderIdentity {
            email: None,
            account_id: None,
            plan: None,
            display_name: None,
        },
    }
}

#[cfg(test)]
mod tests;
