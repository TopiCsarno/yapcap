// SPDX-License-Identifier: MPL-2.0

pub mod account;
pub mod login;
mod moonshot;
pub mod opencode;
pub mod storage;

use crate::config::{Config, ManagedKimiAccountConfig};
use crate::error::KimiError;
use crate::model::{ProviderId, ProviderIdentity, UsageHeadline, UsageSnapshot, UsageWindow};
use chrono::{DateTime, Utc};
use serde::Deserialize;

pub use storage::load_api_key;

const KIMI_API_URL: &str = "https://api.kimi.com/coding/v1/usages";
const KIMI_API_KEY_ENV: &str = "KIMI_API_KEY";
const WEEK_SECONDS: i64 = 7 * 24 * 3600;

#[derive(Debug, Deserialize)]
struct KimiUsageResponse {
    usage: Option<KimiUsage>,
    limits: Option<Vec<KimiLimit>>,
    user: Option<KimiUser>,
    error: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct KimiUsage {
    limit: Option<String>,
    used: Option<String>,
    remaining: Option<String>,
    #[serde(rename = "resetTime")]
    reset_time: Option<String>,
}

#[derive(Debug, Deserialize)]
struct KimiLimit {
    detail: Option<KimiUsage>,
    window: Option<KimiWindow>,
}

#[derive(Debug, Deserialize)]
struct KimiWindow {
    duration: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct KimiUser {
    membership: Option<KimiMembership>,
}

#[derive(Debug, Deserialize)]
struct KimiMembership {
    level: Option<String>,
}

pub fn sync_managed_accounts(config: &mut Config) -> bool {
    let original_len = config.kimi_managed_accounts.len();
    config.kimi_managed_accounts.retain(|account| {
        account.api_key_source.starts_with("env:") || !account.api_key_source.is_empty()
    });
    config.kimi_managed_accounts.len() != original_len
}

pub async fn fetch(
    client: &reqwest::Client,
    account: &ManagedKimiAccountConfig,
) -> Result<UsageSnapshot, KimiError> {
    let api_key = load_api_key(&account.id)
        .ok()
        .filter(|key| !key.is_empty())
        .or_else(|| std::env::var(KIMI_API_KEY_ENV).ok())
        .filter(|key| !key.is_empty())
        .ok_or(KimiError::LoginRequired)?;

    match fetch_kimi(client, &api_key).await {
        Ok(snapshot) => Ok(snapshot),
        Err(error) if should_try_moonshot(&error) => moonshot::fetch(client, &api_key)
            .await
            .map_err(|fallback| select_fallback_error(error, fallback)),
        Err(error) => Err(error),
    }
}

async fn fetch_kimi(client: &reqwest::Client, api_key: &str) -> Result<UsageSnapshot, KimiError> {
    let body = get_body(client, KIMI_API_URL, api_key).await?;
    parse(&body, Utc::now())
}

fn should_try_moonshot(error: &KimiError) -> bool {
    matches!(error, KimiError::LoginRequired | KimiError::NoUsageData)
}

fn select_fallback_error(original: KimiError, fallback: KimiError) -> KimiError {
    match &fallback {
        KimiError::RateLimited { .. } | KimiError::UsageHttp { .. } => fallback,
        KimiError::UsageEndpoint(error) if error.status().is_some() => fallback,
        _ => original,
    }
}

async fn get_body(client: &reqwest::Client, url: &str, api_key: &str) -> Result<String, KimiError> {
    let response = client
        .get(url)
        .header(reqwest::header::ACCEPT, "application/json")
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(KimiError::UsageRequest)?;

    handle_status(&response)?;

    let response = response
        .error_for_status()
        .map_err(KimiError::UsageEndpoint)?;
    response.text().await.map_err(KimiError::UsageEndpoint)
}

fn handle_status(response: &reqwest::Response) -> Result<(), KimiError> {
    match response.status() {
        reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => {
            Err(KimiError::LoginRequired)
        }
        reqwest::StatusCode::TOO_MANY_REQUESTS => {
            let retry_after_secs = response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok());
            Err(KimiError::RateLimited { retry_after_secs })
        }
        status if status.is_server_error() => Err(KimiError::UsageHttp {
            status: status.as_u16(),
        }),
        _ => Ok(()),
    }
}

pub fn parse(body: &str, updated_at: DateTime<Utc>) -> Result<UsageSnapshot, KimiError> {
    let response: KimiUsageResponse = serde_json::from_str(body).map_err(KimiError::DecodeUsage)?;
    if let Some(error) = response.error {
        return Err(KimiError::ApiError {
            message: error.to_string(),
        });
    }

    let mut windows = Vec::new();
    if let Some(usage) = response.usage.as_ref()
        && let Some(used_percent) = used_percent(usage)
    {
        windows.push(window(
            "Weekly".to_string(),
            used_percent,
            Some(WEEK_SECONDS),
            usage.reset_time.as_deref(),
        ));
    }
    if let Some(limits) = response.limits.as_ref() {
        for limit in limits {
            let Some(detail) = limit.detail.as_ref() else {
                continue;
            };
            let Some(duration_minutes) = limit.window.as_ref().and_then(|window| window.duration)
            else {
                continue;
            };
            let Some(used_percent) = used_percent(detail) else {
                continue;
            };
            windows.push(window(
                format!("Rate Limit ({duration_minutes}m)"),
                used_percent,
                duration_minutes.checked_mul(60),
                detail.reset_time.as_deref(),
            ));
        }
    }
    if windows.is_empty() {
        return Err(KimiError::NoUsageData);
    }

    let plan = response
        .user
        .and_then(|user| user.membership)
        .and_then(|membership| membership.level);
    Ok(UsageSnapshot {
        provider: ProviderId::Kimi,
        source: "API Key".to_string(),
        updated_at,
        headline: UsageHeadline(0),
        windows,
        provider_cost: None,
        extra_usage: None,
        identity: ProviderIdentity {
            email: None,
            account_id: None,
            plan,
            display_name: None,
        },
    })
}

fn used_percent(usage: &KimiUsage) -> Option<f32> {
    let limit = usage.limit.as_deref()?.parse::<f32>().ok()?;
    if limit <= 0.0 {
        return None;
    }
    let percent = if let Some(used) = usage
        .used
        .as_deref()
        .and_then(|used| used.parse::<f32>().ok())
    {
        used / limit * 100.0
    } else {
        let remaining = usage
            .remaining
            .as_deref()
            .and_then(|remaining| remaining.parse::<f32>().ok())?;
        100.0 - remaining / limit * 100.0
    };
    Some(percent.clamp(0.0, 100.0))
}

fn window(
    label: String,
    used_percent: f32,
    window_seconds: Option<i64>,
    reset_time: Option<&str>,
) -> UsageWindow {
    let reset_at = reset_time
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc));
    UsageWindow {
        label,
        used_percent,
        reset_description: reset_at.map(|value| value.to_rfc3339()),
        reset_at,
        window_seconds,
        group: None,
    }
}

#[cfg(test)]
mod tests;
