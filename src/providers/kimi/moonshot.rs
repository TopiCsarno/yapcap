// SPDX-License-Identifier: MPL-2.0

use super::get_body;
use crate::error::KimiError;
use crate::model::{ProviderCost, ProviderId, ProviderIdentity, UsageHeadline, UsageSnapshot};
use chrono::{DateTime, Utc};
use serde::Deserialize;

const BALANCE_URL: &str = "https://api.moonshot.ai/v1/users/me/balance";

#[derive(Deserialize)]
struct BalanceResponse {
    data: Option<BalanceData>,
    status: Option<bool>,
}

#[derive(Deserialize)]
struct BalanceData {
    available_balance: Option<f64>,
}

pub(super) async fn fetch(
    client: &reqwest::Client,
    api_key: &str,
) -> Result<UsageSnapshot, KimiError> {
    let body = get_body(client, BALANCE_URL, api_key).await?;
    parse(&body, Utc::now())
}

fn parse(body: &str, updated_at: DateTime<Utc>) -> Result<UsageSnapshot, KimiError> {
    let response: BalanceResponse = serde_json::from_str(body).map_err(KimiError::DecodeUsage)?;
    if response.status == Some(false) {
        return Err(KimiError::NoUsageData);
    }

    let balance = response
        .data
        .and_then(|data| data.available_balance)
        .filter(|balance| balance.is_finite() && *balance >= 0.0)
        .ok_or(KimiError::NoUsageData)?;

    Ok(UsageSnapshot {
        provider: ProviderId::Kimi,
        source: "Moonshot API Key".to_string(),
        updated_at,
        headline: UsageHeadline(0),
        windows: Vec::new(),
        provider_cost: Some(ProviderCost {
            used: balance.abs(),
            limit: None,
            units: "USD".to_string(),
        }),
        extra_usage: None,
        identity: ProviderIdentity {
            email: None,
            account_id: None,
            plan: Some("Moonshot".to_string()),
            display_name: None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_moonshot_balance_without_a_quota_window() {
        let snapshot = parse(
            r#"{"code":0,"data":{"available_balance":140.577263,"voucher_balance":0,"cash_balance":140.577263},"status":true}"#,
            Utc::now(),
        )
        .unwrap();

        assert_eq!(snapshot.provider, ProviderId::Kimi);
        assert_eq!(snapshot.source, "Moonshot API Key");
        assert!(snapshot.windows.is_empty());
        let cost = snapshot.provider_cost.unwrap();
        assert!((cost.used - 140.577263).abs() < 1e-9);
        assert_eq!(cost.limit, None);
        assert_eq!(cost.units, "USD");
        assert_eq!(snapshot.identity.plan.as_deref(), Some("Moonshot"));
    }

    #[test]
    fn accepts_moonshot_zero_balance() {
        let snapshot = parse(
            r#"{"code":0,"data":{"available_balance":0},"status":true}"#,
            Utc::now(),
        )
        .unwrap();
        assert!(snapshot.windows.is_empty());
        assert_eq!(snapshot.provider_cost.unwrap().used, 0.0);
    }

    #[test]
    fn rejects_moonshot_failed_missing_or_invalid_balances() {
        for body in [
            r#"{"status":false,"data":{"available_balance":1}}"#,
            r#"{"status":true,"data":{}}"#,
            r#"{"status":true,"data":{"available_balance":-0.5}}"#,
        ] {
            assert!(matches!(
                parse(body, Utc::now()),
                Err(KimiError::NoUsageData)
            ));
        }
        let overflowing = r#"{"status":true,"data":{"available_balance":1e999}}"#;
        assert!(parse(overflowing, Utc::now()).is_err());
    }
}
