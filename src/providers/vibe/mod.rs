// SPDX-License-Identifier: MPL-2.0

pub mod account;
pub mod login;
pub mod storage;

use crate::config::{Config, ManagedVibeAccountConfig};
use crate::error::VibeError;
use crate::model::{ProviderId, UsageSnapshot};
use chrono::{DateTime, Utc};
use serde::Deserialize;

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
    reset_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VibeBudgetResponse {
    #[serde(default)]
    vibe_budget: Option<VibeBudgetDetail>,
}

pub fn sync_managed_accounts(config: &mut Config) -> bool {
    let mut changed = false;
    let original_len = config.vibe_managed_accounts.len();
    config.vibe_managed_accounts.retain(|account| {
        if account.api_key_source.starts_with("env:") || !account.api_key_source.is_empty() {
            true
        } else {
            changed = true;
            false
        }
    });
    if config.vibe_managed_accounts.len() != original_len {
        changed = true;
    }
    changed
}

pub async fn fetch(
    client: &reqwest::Client,
    account: &ManagedVibeAccountConfig,
) -> Result<UsageSnapshot, VibeError> {
    let api_key = load_api_key(&account.id)
        .ok()
        .filter(|key| !key.is_empty())
        .or_else(|| std::env::var(MISTRAL_API_KEY_ENV).ok())
        .ok_or(VibeError::LoginRequired)?;

    if api_key.is_empty() {
        return Err(VibeError::LoginRequired);
    }

    let updated_at = Utc::now();
    let (subscription, budget) = tokio::join!(
        fetch_subscription(client, &api_key),
        fetch_budget(client, &api_key)
    );
    let subscription = subscription?;
    let budget = budget?;

    parse(&subscription, &budget, updated_at)
}

async fn fetch_subscription(
    client: &reqwest::Client,
    api_key: &str,
) -> Result<VibeSubscriptionResponse, VibeError> {
    let response = client
        .get(format!("{MISTRAL_API_BASE}/billing/subscription"))
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(VibeError::UsageRequest)?;

    match response.status() {
        reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => {
            return Err(VibeError::LoginRequired);
        }
        reqwest::StatusCode::TOO_MANY_REQUESTS => {
            return Err(VibeError::RateLimited {
                retry_after_secs: retry_after_secs(&response),
            });
        }
        status if status.is_server_error() => {
            return Err(VibeError::UsageHttp {
                status: status.as_u16(),
            });
        }
        _ => {}
    }

    let response = response
        .error_for_status()
        .map_err(VibeError::UsageEndpoint)?;
    let body = response.text().await.map_err(VibeError::UsageRequest)?;
    serde_json::from_str(&body).map_err(VibeError::DecodeUsage)
}

async fn fetch_budget(
    client: &reqwest::Client,
    api_key: &str,
) -> Result<VibeBudgetResponse, VibeError> {
    let response = client
        .get(format!("{MISTRAL_API_BASE}/billing/budget"))
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(VibeError::UsageRequest)?;

    match response.status() {
        reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => {
            return Err(VibeError::LoginRequired);
        }
        reqwest::StatusCode::TOO_MANY_REQUESTS => {
            return Err(VibeError::RateLimited {
                retry_after_secs: retry_after_secs(&response),
            });
        }
        reqwest::StatusCode::NOT_FOUND => {
            return Ok(VibeBudgetResponse { vibe_budget: None });
        }
        status if status.is_server_error() => {
            return Err(VibeError::UsageHttp {
                status: status.as_u16(),
            });
        }
        _ => {}
    }

    let response = response
        .error_for_status()
        .map_err(VibeError::UsageEndpoint)?;
    let body = response.text().await.map_err(VibeError::UsageRequest)?;
    serde_json::from_str(&body).map_err(VibeError::DecodeUsage)
}

fn retry_after_secs(response: &reqwest::Response) -> Option<u64> {
    response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
}

fn parse(
    subscription: &VibeSubscriptionResponse,
    budget: &VibeBudgetResponse,
    updated_at: DateTime<Utc>,
) -> Result<UsageSnapshot, VibeError> {
    let budget = budget.vibe_budget.as_ref().ok_or(VibeError::NoUsageData)?;

    let used_percent = budget.usage_percentage.clamp(0.0, 100.0);
    let reset_at = budget
        .reset_at
        .as_deref()
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc));

    let windows = vec![crate::model::UsageWindow {
        label: "Monthly".to_string(),
        used_percent,
        reset_at,
        window_seconds: None,
        reset_description: budget.reset_at.clone(),
        group: None,
    }];

    Ok(UsageSnapshot {
        provider: ProviderId::Vibe,
        source: "API Key".to_string(),
        updated_at,
        headline: crate::model::UsageHeadline(0),
        windows,
        provider_cost: None,
        extra_usage: None,
        identity: crate::model::ProviderIdentity {
            email: None,
            account_id: None,
            plan: subscription.plan_name.clone(),
            display_name: None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn parse_monthly_budget_window() {
        let subscription = VibeSubscriptionResponse {
            plan_name: Some("Pro".to_string()),
        };
        let budget = VibeBudgetResponse {
            vibe_budget: Some(VibeBudgetDetail {
                usage_percentage: 41.5,
                reset_at: Some("2026-12-01T00:00:00Z".to_string()),
            }),
        };

        let snapshot = parse(&subscription, &budget, Utc::now()).unwrap();

        assert_eq!(snapshot.provider, ProviderId::Vibe);
        assert_eq!(snapshot.windows.len(), 1);
        assert_eq!(snapshot.windows[0].label, "Monthly");
        assert!((snapshot.windows[0].used_percent - 41.5).abs() < 0.001);
        assert_eq!(snapshot.identity.plan.as_deref(), Some("Pro"));
    }

    #[test]
    fn parse_without_budget_reports_no_usage_data() {
        let subscription = VibeSubscriptionResponse {
            plan_name: Some("Pro".to_string()),
        };
        let budget = VibeBudgetResponse { vibe_budget: None };

        let result = parse(&subscription, &budget, Utc::now());

        assert!(matches!(result, Err(VibeError::NoUsageData)));
    }

    #[test]
    fn parse_clamps_out_of_range_percentages() {
        let subscription = VibeSubscriptionResponse { plan_name: None };
        let budget = VibeBudgetResponse {
            vibe_budget: Some(VibeBudgetDetail {
                usage_percentage: 130.0,
                reset_at: None,
            }),
        };

        let snapshot = parse(&subscription, &budget, Utc::now()).unwrap();

        assert_eq!(snapshot.windows[0].used_percent, 100.0);
    }

    #[test]
    fn parse_parses_reset_timestamp() {
        let subscription = VibeSubscriptionResponse { plan_name: None };
        let budget = VibeBudgetResponse {
            vibe_budget: Some(VibeBudgetDetail {
                usage_percentage: 10.0,
                reset_at: Some("2026-12-01T00:00:00Z".to_string()),
            }),
        };

        let snapshot = parse(&subscription, &budget, Utc::now()).unwrap();

        assert_eq!(
            snapshot.windows[0].reset_at,
            Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).single()
        );
    }

    #[test]
    fn parse_ignores_unknown_response_fields() {
        let subscription: VibeSubscriptionResponse =
            serde_json::from_str(r#"{"plan_name": "Pro", "vibe_payg_enabled": true}"#).unwrap();
        let budget: VibeBudgetResponse = serde_json::from_str(
            r#"{"vibe_budget": {"usage_percentage": 12.0, "initial_budget": 25.0, "payg_enabled": false}}"#,
        )
        .unwrap();

        let snapshot = parse(&subscription, &budget, Utc::now()).unwrap();

        assert_eq!(snapshot.identity.plan.as_deref(), Some("Pro"));
        assert_eq!(snapshot.windows[0].used_percent, 12.0);
    }

    #[test]
    fn sync_managed_accounts_filters_empty_sources() {
        let mut config = Config {
            vibe_managed_accounts: vec![
                ManagedVibeAccountConfig {
                    id: "vibe-1".to_string(),
                    label: "Test".to_string(),
                    api_key_source: "env:MISTRAL_API_KEY".to_string(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                    last_authenticated_at: None,
                },
                ManagedVibeAccountConfig {
                    id: "vibe-2".to_string(),
                    label: "Empty".to_string(),
                    api_key_source: "".to_string(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                    last_authenticated_at: None,
                },
            ],
            ..Config::default()
        };
        let changed = sync_managed_accounts(&mut config);
        assert!(changed);
        assert_eq!(config.vibe_managed_accounts.len(), 1);
        assert_eq!(config.vibe_managed_accounts[0].id, "vibe-1");
    }
}
