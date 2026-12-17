// SPDX-License-Identifier: MPL-2.0

pub mod account;
pub(crate) mod dotenv;
pub mod login;
pub mod storage;

#[cfg(test)]
mod tests;

use crate::config::{Config, ManagedVibeAccountConfig};
use crate::error::VibeError;
use crate::model::{ProviderId, ProviderIdentity, UsageHeadline, UsageSnapshot, UsageWindow};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde::de::DeserializeOwned;

pub use account::discover_accounts;
pub use login::{VibeLoginEvent, VibeLoginState};
pub use storage::load_api_key;

const MISTRAL_API_BASE: &str = "https://api.mistral.ai/v1";
pub(crate) const MISTRAL_API_KEY_ENV: &str = "MISTRAL_API_KEY";

#[derive(Debug, Deserialize)]
struct VibeSubscriptionResponse {
    plan_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VibeBudgetDetail {
    usage_percentage: f32,
    #[serde(default)]
    initial_budget: f64,
    #[serde(default)]
    reset_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VibeBudgetResponse {
    #[serde(default)]
    vibe_budget: Option<VibeBudgetDetail>,
}

pub fn sync_managed_accounts(config: &mut Config) -> bool {
    let original_len = config.vibe_managed_accounts.len();
    config
        .vibe_managed_accounts
        .retain(|account| !account.api_key_source.is_empty());
    config.vibe_managed_accounts.len() != original_len
}

pub async fn fetch(
    client: &reqwest::Client,
    account: &ManagedVibeAccountConfig,
) -> Result<UsageSnapshot, VibeError> {
    let api_key = load_api_key(&account.id)
        .ok()
        .filter(|key| !key.is_empty())
        .or_else(|| std::env::var(MISTRAL_API_KEY_ENV).ok())
        .filter(|key| !key.is_empty())
        .ok_or(VibeError::LoginRequired)?;

    fetch_at(client, MISTRAL_API_BASE, &api_key).await
}

async fn fetch_at(
    client: &reqwest::Client,
    api_base: &str,
    api_key: &str,
) -> Result<UsageSnapshot, VibeError> {
    let updated_at = Utc::now();
    let subscription_url = format!("{api_base}/billing/subscription");
    let budget_url = format!("{api_base}/billing/budget");
    let (subscription, budget) = tokio::join!(
        get_json::<VibeSubscriptionResponse>(client, &subscription_url, api_key),
        get_json::<VibeBudgetResponse>(client, &budget_url, api_key),
    );
    let budget = budget?;

    parse(subscription.ok().as_ref(), &budget, updated_at)
}

async fn get_json<T: DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
    api_key: &str,
) -> Result<T, VibeError> {
    let response = client
        .get(url)
        .header(reqwest::header::ACCEPT, "application/json")
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(VibeError::UsageRequest)?;

    if let Some(error) = status_error(response.status(), retry_after_secs(&response)) {
        return Err(error);
    }

    let response = response
        .error_for_status()
        .map_err(VibeError::UsageEndpoint)?;
    let body = response.text().await.map_err(VibeError::UsageRequest)?;
    serde_json::from_str(&body).map_err(VibeError::DecodeUsage)
}

fn status_error(status: reqwest::StatusCode, retry_after_secs: Option<u64>) -> Option<VibeError> {
    match status {
        reqwest::StatusCode::UNAUTHORIZED => Some(VibeError::LoginRequired),
        reqwest::StatusCode::FORBIDDEN => Some(VibeError::BudgetPermissionRequired),
        reqwest::StatusCode::NOT_FOUND => Some(VibeError::NoUsageData),
        reqwest::StatusCode::TOO_MANY_REQUESTS => Some(VibeError::RateLimited { retry_after_secs }),
        status if status.is_server_error() => Some(VibeError::UsageHttp {
            status: status.as_u16(),
        }),
        _ => None,
    }
}

fn retry_after_secs(response: &reqwest::Response) -> Option<u64> {
    response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
}

fn parse(
    subscription: Option<&VibeSubscriptionResponse>,
    budget: &VibeBudgetResponse,
    updated_at: DateTime<Utc>,
) -> Result<UsageSnapshot, VibeError> {
    let budget = budget
        .vibe_budget
        .as_ref()
        .filter(|detail| detail.initial_budget > 0.0)
        .ok_or(VibeError::NoUsageData)?;

    let used_percent = budget.usage_percentage.clamp(0.0, 100.0);
    let reset_at = budget
        .reset_at
        .as_deref()
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc));

    let windows = vec![UsageWindow {
        label: "Monthly".to_string(),
        used_percent,
        reset_at,
        window_seconds: None,
        reset_description: reset_at.map(|value| value.to_rfc3339()),
        group: None,
    }];

    Ok(UsageSnapshot {
        provider: ProviderId::Vibe,
        source: "API Key".to_string(),
        updated_at,
        headline: UsageHeadline(0),
        windows,
        provider_cost: None,
        extra_usage: None,
        identity: ProviderIdentity {
            email: None,
            account_id: None,
            plan: subscription.and_then(|sub| sub.plan_name.clone()),
            display_name: None,
        },
    })
}
