// SPDX-License-Identifier: MPL-2.0

pub mod account;
pub mod login;
pub mod opencode;
pub mod storage;

use crate::config::{Config, ManagedSyntheticAccountConfig};
use crate::error::SyntheticError;
use crate::model::{
    ProviderCost, ProviderId, ProviderIdentity, UsageHeadline, UsageSnapshot, UsageWindow,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;

pub use storage::load_api_key;

const SYNTHETIC_QUOTAS_URL: &str = "https://api.synthetic.new/v2/quotas";
const FIVE_HOUR_SECONDS: i64 = 5 * 3600;
const WEEK_SECONDS: i64 = 7 * 24 * 3600;
const HOUR_SECONDS: i64 = 3600;
const DAY_SECONDS: i64 = 24 * 3600;
const FIVE_HOUR_TICK_SECONDS: i64 = 15 * 60;
const FIVE_HOUR_TICK_FRACTION: f32 = 0.05;
const WEEK_TICK_SECONDS: i64 = 202 * 60;
const WEEK_TICK_FRACTION: f32 = 0.02;

#[derive(Debug, Deserialize)]
struct SyntheticQuotasResponse {
    subscription: Option<WindowQuota>,
    search: Option<SearchQuota>,
    #[serde(rename = "freeToolCalls")]
    free_tool_calls: Option<WindowQuota>,
    #[serde(rename = "weeklyTokenLimit")]
    weekly_token_limit: Option<WeeklyTokenLimit>,
    #[serde(rename = "rollingFiveHourLimit")]
    rolling_five_hour_limit: Option<RollingFiveHourLimit>,
}

#[derive(Debug, Deserialize)]
struct WindowQuota {
    limit: Option<f64>,
    requests: Option<f64>,
    #[serde(rename = "renewsAt")]
    renews_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchQuota {
    hourly: Option<WindowQuota>,
}

#[derive(Debug, Deserialize)]
struct WeeklyTokenLimit {
    #[serde(rename = "nextRegenAt")]
    next_regen_at: Option<String>,
    #[serde(rename = "percentRemaining")]
    percent_remaining: Option<f64>,
    #[serde(rename = "maxCredits")]
    max_credits: Option<String>,
    #[serde(rename = "remainingCredits")]
    remaining_credits: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RollingFiveHourLimit {
    #[serde(rename = "nextTickAt")]
    next_tick_at: Option<String>,
    remaining: Option<f64>,
    max: Option<f64>,
}

pub fn sync_managed_accounts(config: &mut Config) -> bool {
    let original_len = config.synthetic_managed_accounts.len();
    config.synthetic_managed_accounts.retain(|account| {
        account.api_key_source.starts_with("env:") || !account.api_key_source.is_empty()
    });
    config.synthetic_managed_accounts.len() != original_len
}

#[must_use]
pub fn regeneration_tick_for(
    window_seconds: Option<i64>,
) -> Option<crate::model::RegenerationTick> {
    match window_seconds {
        Some(seconds) if seconds == FIVE_HOUR_SECONDS => Some(crate::model::RegenerationTick {
            interval_seconds: FIVE_HOUR_TICK_SECONDS,
            fraction: FIVE_HOUR_TICK_FRACTION,
        }),
        Some(seconds) if seconds == WEEK_SECONDS => Some(crate::model::RegenerationTick {
            interval_seconds: WEEK_TICK_SECONDS,
            fraction: WEEK_TICK_FRACTION,
        }),
        _ => None,
    }
}

pub async fn fetch(
    client: &reqwest::Client,
    account: &ManagedSyntheticAccountConfig,
) -> Result<UsageSnapshot, SyntheticError> {
    let api_key = load_api_key(&account.id)
        .ok()
        .filter(|key| !key.is_empty())
        .ok_or(SyntheticError::LoginRequired)?;

    let response = client
        .get(SYNTHETIC_QUOTAS_URL)
        .header(reqwest::header::ACCEPT, "application/json")
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(SyntheticError::UsageRequest)?;

    if let Some(error) = status_error(response.status()) {
        return Err(error);
    }

    let response = response
        .error_for_status()
        .map_err(SyntheticError::UsageEndpoint)?;
    let body = response
        .text()
        .await
        .map_err(SyntheticError::UsageEndpoint)?;
    parse(&body, Utc::now())
}

fn status_error(status: reqwest::StatusCode) -> Option<SyntheticError> {
    match status {
        reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => {
            Some(SyntheticError::LoginRequired)
        }
        status if status.is_server_error() => Some(SyntheticError::UsageHttp {
            status: status.as_u16(),
        }),
        _ => None,
    }
}

pub fn parse(body: &str, updated_at: DateTime<Utc>) -> Result<UsageSnapshot, SyntheticError> {
    let response: SyntheticQuotasResponse =
        serde_json::from_str(body).map_err(SyntheticError::DecodeUsage)?;

    let mut windows = Vec::new();
    let mut provider_cost = None;

    if let Some(window) = five_hour_window(&response) {
        windows.push(window);
    }
    if let Some((window, cost)) = weekly_credits_window(response.weekly_token_limit.as_ref()) {
        windows.push(window);
        provider_cost = cost;
    }
    if let Some(window) = search_window(response.search.as_ref()) {
        windows.push(window);
    }
    if let Some(window) = tool_calls_window(response.free_tool_calls.as_ref()) {
        windows.push(window);
    }
    if windows.is_empty() {
        return Err(SyntheticError::NoUsageData);
    }

    Ok(UsageSnapshot {
        provider: ProviderId::Synthetic,
        source: "API Key".to_string(),
        updated_at,
        headline: UsageHeadline(0),
        windows,
        provider_cost,
        extra_usage: None,
        identity: ProviderIdentity::default(),
    })
}

fn five_hour_window(response: &SyntheticQuotasResponse) -> Option<UsageWindow> {
    rolling_window(response.rolling_five_hour_limit.as_ref())
        .or_else(|| subscription_window(response.subscription.as_ref()))
}

fn rolling_window(rolling: Option<&RollingFiveHourLimit>) -> Option<UsageWindow> {
    let rolling = rolling?;
    let max = rolling.max.filter(|max| *max > 0.0)?;
    let remaining = rolling.remaining.unwrap_or(0.0);
    let used_percent = ((max - remaining) / max * 100.0).clamp(0.0, 100.0) as f32;
    Some(window(
        "5-hour".to_string(),
        used_percent,
        Some(FIVE_HOUR_SECONDS),
        rolling.next_tick_at.as_deref(),
    ))
}

fn subscription_window(subscription: Option<&WindowQuota>) -> Option<UsageWindow> {
    let subscription = subscription?;
    let limit = subscription.limit.filter(|limit| *limit > 0.0)?;
    let used = subscription.requests.unwrap_or(0.0);
    let used_percent = (used / limit * 100.0).clamp(0.0, 100.0) as f32;
    Some(window(
        "5-hour".to_string(),
        used_percent,
        Some(FIVE_HOUR_SECONDS),
        subscription.renews_at.as_deref(),
    ))
}

fn weekly_credits_window(
    weekly: Option<&WeeklyTokenLimit>,
) -> Option<(UsageWindow, Option<ProviderCost>)> {
    let weekly = weekly?;
    let percent_remaining = weekly.percent_remaining?;
    let used_percent = (100.0 - percent_remaining).clamp(0.0, 100.0) as f32;
    Some((
        window(
            "Weekly credits".to_string(),
            used_percent,
            Some(WEEK_SECONDS),
            weekly.next_regen_at.as_deref(),
        ),
        weekly_cost(weekly),
    ))
}

fn weekly_cost(weekly: &WeeklyTokenLimit) -> Option<ProviderCost> {
    let max = parse_credits(weekly.max_credits.as_deref())?;
    let remaining = parse_credits(weekly.remaining_credits.as_deref())?;
    Some(ProviderCost {
        used: (max - remaining).max(0.0),
        limit: Some(max),
        units: "USD".to_string(),
    })
}

fn search_window(search: Option<&SearchQuota>) -> Option<UsageWindow> {
    let hourly = search?.hourly.as_ref()?;
    let limit = hourly.limit?;
    if limit <= 0.0 {
        return None;
    }
    let used = hourly.requests.unwrap_or(0.0);
    let used_percent = (used / limit * 100.0).clamp(0.0, 100.0) as f32;
    Some(window(
        "Search (1h)".to_string(),
        used_percent,
        Some(HOUR_SECONDS),
        hourly.renews_at.as_deref(),
    ))
}

fn tool_calls_window(free_tool_calls: Option<&WindowQuota>) -> Option<UsageWindow> {
    let quota = free_tool_calls?;
    let limit = quota.limit?;
    if limit <= 0.0 {
        return None;
    }
    let used = quota.requests.unwrap_or(0.0);
    let used_percent = (used / limit * 100.0).clamp(0.0, 100.0) as f32;
    Some(window(
        "Free tool calls (24h)".to_string(),
        used_percent,
        Some(DAY_SECONDS),
        quota.renews_at.as_deref(),
    ))
}

fn parse_credits(value: Option<&str>) -> Option<f64> {
    let value = value?;
    let cleaned: String = value
        .chars()
        .filter(|character| character.is_ascii_digit() || *character == '.')
        .collect();
    cleaned.parse::<f64>().ok()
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
