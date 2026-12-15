// SPDX-License-Identifier: MPL-2.0

use super::*;

const UPDATED_AT: &str = "2026-08-04T06:21:48Z";

fn updated_at() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(UPDATED_AT)
        .unwrap()
        .with_timezone(&Utc)
}

#[test]
fn parses_used_usage_and_rate_limit_windows() {
    let snapshot = parse(
        r#"{
            "usage":{"limit":"100","used":"40","resetTime":"2026-08-05T06:21:48Z"},
            "limits":[{"window":{"duration":300,"timeUnit":"TIME_UNIT_MINUTE"},"detail":{"limit":"100","used":"15","resetTime":"2026-08-04T07:21:48Z"}}],
            "user":{"membership":{"level":"LEVEL_INTERMEDIATE"}}
        }"#,
        updated_at(),
    )
    .unwrap();

    assert_eq!(snapshot.provider, ProviderId::Kimi);
    assert_eq!(snapshot.windows.len(), 2);
    assert_eq!(snapshot.windows[0].label, "Weekly");
    assert_eq!(snapshot.windows[0].used_percent, 40.0);
    assert!(snapshot.windows[0].reset_at.is_some());
    assert_eq!(snapshot.windows[0].window_seconds, Some(7 * 24 * 3600));
    assert_eq!(snapshot.windows[1].label, "Rate Limit (300m)");
    assert!((snapshot.windows[1].used_percent - 15.0).abs() < 0.001);
    assert_eq!(snapshot.windows[1].window_seconds, Some(18_000));
    assert_eq!(
        snapshot.identity.plan.as_deref(),
        Some("LEVEL_INTERMEDIATE")
    );
}

#[test]
fn parses_remaining_only_windows() {
    let snapshot = parse(
        r#"{
            "usage":{"limit":"100","remaining":"25"},
            "limits":[{"window":{"duration":60},"detail":{"limit":"200","remaining":"50"}}]
        }"#,
        updated_at(),
    )
    .unwrap();

    assert_eq!(snapshot.windows[0].used_percent, 75.0);
    assert_eq!(snapshot.windows[1].used_percent, 75.0);
}

#[test]
fn parses_weekly_usage_without_limits() {
    let snapshot = parse(
        r#"{"usage":{"limit":"100","used":"40","resetTime":"2026-08-05T06:21:48Z"}}"#,
        updated_at(),
    )
    .unwrap();

    assert_eq!(snapshot.windows.len(), 1);
    assert_eq!(snapshot.windows[0].label, "Weekly");
}

#[test]
fn rejects_empty_windows() {
    let result = parse(
        r#"{"usage":{"limit":"0","used":"0"},"limits":[]}"#,
        updated_at(),
    );

    assert!(matches!(result, Err(KimiError::NoUsageData)));
}

#[test]
fn rejects_invalid_json() {
    let result = parse("not-json", updated_at());

    assert!(matches!(result, Err(KimiError::DecodeUsage(_))));
}

#[test]
fn parses_api_errors() {
    let result = parse(r#"{"error":{"message":"invalid request"}}"#, updated_at());

    assert!(matches!(result, Err(KimiError::ApiError { .. })));
}

#[test]
fn falls_back_only_when_kimi_rejects_the_key_or_has_no_usage() {
    assert!(should_try_moonshot(&KimiError::LoginRequired));
    assert!(should_try_moonshot(&KimiError::NoUsageData));
    assert!(!should_try_moonshot(&KimiError::UsageHttp { status: 503 }));
    assert!(!should_try_moonshot(&KimiError::RateLimited {
        retry_after_secs: Some(20),
    }));
}

#[test]
fn keeps_the_kimi_error_when_moonshot_rejects_the_key_or_has_no_balance() {
    assert!(matches!(
        select_fallback_error(KimiError::NoUsageData, KimiError::LoginRequired),
        KimiError::NoUsageData
    ));
    assert!(matches!(
        select_fallback_error(KimiError::LoginRequired, KimiError::NoUsageData),
        KimiError::LoginRequired
    ));
}

#[test]
fn surfaces_informative_moonshot_errors() {
    assert!(matches!(
        select_fallback_error(
            KimiError::LoginRequired,
            KimiError::RateLimited {
                retry_after_secs: Some(20),
            },
        ),
        KimiError::RateLimited {
            retry_after_secs: Some(20),
        }
    ));
    assert!(matches!(
        select_fallback_error(KimiError::NoUsageData, KimiError::UsageHttp { status: 503 }),
        KimiError::UsageHttp { status: 503 }
    ));
}

#[test]
fn sync_managed_accounts_filters_empty_sources() {
    let now = Utc::now();
    let mut config = Config {
        kimi_managed_accounts: vec![
            ManagedKimiAccountConfig {
                id: "kimi-1".to_string(),
                label: "Configured".to_string(),
                api_key_source: "env:KIMI_API_KEY".to_string(),
                created_at: now,
                updated_at: now,
                last_authenticated_at: None,
            },
            ManagedKimiAccountConfig {
                id: "kimi-2".to_string(),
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
    assert_eq!(config.kimi_managed_accounts.len(), 1);
    assert_eq!(config.kimi_managed_accounts[0].id, "kimi-1");
}
