// SPDX-License-Identifier: MPL-2.0

use super::get_body;
use crate::error::KimiError;
use crate::model::{ProviderCost, ProviderId, ProviderIdentity, UsageHeadline, UsageSnapshot};
use chrono::{DateTime, Utc};
use serde::Deserialize;

const MOONSHOT_API_URL: &str = "https://api.moonshot.ai/v1/users/me/balance";

#[derive(Debug, Deserialize)]
struct MoonshotBalanceResponse {
    data: Option<MoonshotBalanceData>,
    status: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct MoonshotBalanceData {
    available_balance: Option<f64>,
}

pub(super) async fn fetch(
    client: &reqwest::Client,
    api_key: &str,
) -> Result<UsageSnapshot, KimiError> {
    let body = get_body(client, MOONSHOT_API_URL, api_key).await?;
    parse(&body, Utc::now())
}

fn parse(body: &str, updated_at: DateTime<Utc>) -> Result<UsageSnapshot, KimiError> {
    let response: MoonshotBalanceResponse =
        serde_json::from_str(body).map_err(KimiError::DecodeUsage)?;

    if response.status == Some(false) {
        return Err(KimiError::NoUsageData);
    }

    let available_balance = response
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
            used: available_balance,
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

    fn updated_at() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-05-01T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn parses_balance_as_credits_without_usage_window() {
        let snapshot = parse(
            r#"{"code":0,"data":{"available_balance":40.577263,"voucher_balance":0,"cash_balance":40.577263},"scode":"0x0","status":true}"#,
            updated_at(),
        )
        .unwrap();

        assert_eq!(snapshot.provider, ProviderId::Kimi);
        assert_eq!(snapshot.source, "Moonshot API Key");
        assert!(snapshot.windows.is_empty());
        let cost = snapshot.provider_cost.expect("moonshot balance cost");
        assert!((cost.used - 40.577263).abs() < 1e-9);
        assert_eq!(cost.limit, None);
        assert_eq!(cost.units, "USD");
        assert_eq!(snapshot.identity.plan.as_deref(), Some("Moonshot"));
    }

    #[test]
    fn keeps_balance_above_one_hundred_unclamped() {
        let snapshot = parse(
            r#"{"data":{"available_balance":150.5},"status":true}"#,
            updated_at(),
        )
        .unwrap();

        let cost = snapshot.provider_cost.unwrap();
        assert!((cost.used - 150.5).abs() < f64::EPSILON);
        assert_eq!(cost.limit, None);
    }

    #[test]
    fn accepts_zero_balance() {
        let snapshot = parse(
            r#"{"code":0,"data":{"available_balance":0},"status":true}"#,
            updated_at(),
        )
        .unwrap();

        let cost = snapshot.provider_cost.expect("zero balance cost");
        assert!(cost.used.abs() < f64::EPSILON);
    }

    #[test]
    fn rejects_negative_balance() {
        let result = parse(
            r#"{"data":{"available_balance":-1.5},"status":true}"#,
            updated_at(),
        );

        assert!(matches!(result, Err(KimiError::NoUsageData)));
    }

    #[test]
    fn rejects_failed_status() {
        let result = parse(r#"{"code":1,"data":null,"status":false}"#, updated_at());

        assert!(matches!(result, Err(KimiError::NoUsageData)));
    }

    #[test]
    fn rejects_missing_balance() {
        let result = parse(r#"{"data":{},"status":true}"#, updated_at());

        assert!(matches!(result, Err(KimiError::NoUsageData)));
    }
}
