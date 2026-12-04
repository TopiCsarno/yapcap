// SPDX-License-Identifier: MPL-2.0

use super::*;

const UPDATED_AT: &str = "2026-08-04T06:21:48Z";

fn updated_at() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(UPDATED_AT)
        .unwrap()
        .with_timezone(&Utc)
}

#[test]
fn parses_credits_usage() {
    let snapshot = parse(
        r#"{"data":{"total_credits":140.0,"total_usage":70.0}}"#,
        updated_at(),
    )
    .unwrap();

    assert_eq!(snapshot.provider, ProviderId::OpenRouter);
    assert_eq!(snapshot.source, "API Key");
    assert_eq!(snapshot.windows.len(), 1);
    assert_eq!(snapshot.windows[0].label, "Credits");
    assert!((snapshot.windows[0].used_percent - 50.0).abs() < 0.001);
    assert_eq!(snapshot.windows[0].window_seconds, None);
    assert_eq!(snapshot.windows[0].reset_at, None);
    assert_eq!(snapshot.windows[0].group, None);
    assert_eq!(snapshot.identity.plan, None);
    let cost = snapshot.provider_cost.expect("credits provider cost");
    assert_eq!(cost.used, 70.0);
    assert_eq!(cost.limit, Some(140.0));
    assert_eq!(cost.units, "USD");
}

#[test]
fn credits_usage_is_clamped_to_a_hundred() {
    let snapshot = parse(
        r#"{"data":{"total_credits":10.0,"total_usage":25.0}}"#,
        updated_at(),
    )
    .unwrap();

    assert!((snapshot.windows[0].used_percent - 100.0).abs() < 0.001);
}

#[test]
fn zero_total_credits_treats_usage_as_zero() {
    let snapshot = parse(
        r#"{"data":{"total_credits":0.0,"total_usage":5.0}}"#,
        updated_at(),
    )
    .unwrap();

    assert_eq!(snapshot.windows[0].used_percent, 0.0);
    assert_eq!(snapshot.provider_cost, None);
}

#[test]
fn parses_key_fallback_usage() {
    let snapshot = parse_key(
        r#"{"data":{"label":"key","limit":100.0,"usage":40.0,"limit_remaining":60.0,"is_free_tier":false}}"#,
        updated_at(),
    )
    .unwrap();

    assert!((snapshot.windows[0].used_percent - 40.0).abs() < 0.001);
    let cost = snapshot.provider_cost.expect("key fallback provider cost");
    assert_eq!(cost.used, 40.0);
    assert_eq!(cost.limit, Some(100.0));
    assert_eq!(cost.units, "USD");
}

#[test]
fn key_fallback_rejects_null_or_zero_limit() {
    assert!(matches!(
        parse_key(r#"{"data":{"limit":null,"usage":1.0}}"#, updated_at()),
        Err(OpenRouterError::NoUsageData)
    ));
    assert!(matches!(
        parse_key(r#"{"data":{"limit":0.0,"usage":1.0}}"#, updated_at()),
        Err(OpenRouterError::NoUsageData)
    ));
}

#[test]
fn rejects_empty_credit_fields() {
    assert!(matches!(
        parse(r#"{"data":{"total_credits":10.0}}"#, updated_at()),
        Err(OpenRouterError::NoUsageData)
    ));
}

#[test]
fn rejects_invalid_json() {
    assert!(matches!(
        parse("not-json", updated_at()),
        Err(OpenRouterError::DecodeUsage(_))
    ));
}

#[test]
fn parses_api_errors() {
    let result = parse(r#"{"error":{"message":"invalid request"}}"#, updated_at());

    assert!(matches!(result, Err(OpenRouterError::ApiError { .. })));
}

#[test]
fn sync_managed_accounts_filters_empty_sources() {
    let now = Utc::now();
    let mut config = Config {
        openrouter_managed_accounts: vec![
            ManagedOpenRouterAccountConfig {
                id: "openrouter-1".to_string(),
                label: "Configured".to_string(),
                api_key_source: "env:OPENROUTER_API_KEY".to_string(),
                created_at: now,
                updated_at: now,
                last_authenticated_at: None,
            },
            ManagedOpenRouterAccountConfig {
                id: "openrouter-2".to_string(),
                label: "Empty".to_string(),
                api_key_source: String::new(),
                created_at: now,
                updated_at: now,
                last_authenticated_at: None,
            },
        ],
        ..Config::default()
    };

    assert!(sync_managed_accounts(&mut config));
    assert_eq!(config.openrouter_managed_accounts.len(), 1);
    assert_eq!(config.openrouter_managed_accounts[0].id, "openrouter-1");
}
