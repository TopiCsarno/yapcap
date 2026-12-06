// SPDX-License-Identifier: MPL-2.0

use super::*;

const UPDATED_AT: &str = "2026-09-14T04:25:00Z";

fn updated_at() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(UPDATED_AT)
        .unwrap()
        .with_timezone(&Utc)
}

fn live_response() -> String {
    r#"{
        "subscription": {
            "limit": 1250,
            "requests": 0,
            "renewsAt": "2026-09-14T08:52:30.235Z"
        },
        "search": {
            "hourly": {
                "limit": 250,
                "requests": 1,
                "renewsAt": "2026-09-14T04:43:59.236Z"
            }
        },
        "freeToolCalls": {
            "limit": 0,
            "requests": 0,
            "renewsAt": "2026-09-15T03:52:30.240Z"
        },
        "weeklyTokenLimit": {
            "nextRegenAt": "2026-09-14T04:25:34.000Z",
            "percentRemaining": 76.91566326666667,
            "maxCredits": "$60.00",
            "remainingCredits": "$46.14",
            "nextRegenCredits": "$1.20"
        },
            "rollingFiveHourLimit": {
                "nextTickAt": "2026-09-14T04:00:08.000Z",
                "tickPercent": 0.05,
                "remaining": 1000,
                "max": 1250,
                "limited": false
            }
    }"#
    .to_string()
}

#[test]
fn parses_live_quota_shape_into_windows() {
    let snapshot = parse(&live_response(), updated_at()).unwrap();

    assert_eq!(snapshot.provider, ProviderId::Synthetic);
    assert_eq!(snapshot.source, "API Key");
    assert_eq!(snapshot.windows.len(), 3);

    assert_eq!(snapshot.windows[0].label, "5-hour");
    assert!((snapshot.windows[0].used_percent - 20.0).abs() < 0.001);
    assert_eq!(
        snapshot.windows[0].reset_at.map(|value| value.to_rfc3339()),
        Some("2026-09-14T04:00:08+00:00".to_string())
    );
    assert_eq!(snapshot.windows[0].window_seconds, Some(18_000));

    assert_eq!(snapshot.windows[1].label, "Weekly credits");
    assert!((snapshot.windows[1].used_percent - 23.084).abs() < 0.01);
    assert_eq!(snapshot.windows[1].window_seconds, Some(604_800));

    assert_eq!(snapshot.windows[2].label, "Search (1h)");
    assert!((snapshot.windows[2].used_percent - 0.4).abs() < 0.001);
    assert_eq!(snapshot.windows[2].window_seconds, Some(3_600));

    assert_eq!(
        snapshot.provider_cost,
        Some(ProviderCost {
            used: 13.86,
            limit: Some(60.0),
            units: "USD".to_string()
        })
    );
}

#[test]
fn subscription_fallback_builds_five_hour_window() {
    let snapshot = parse(
        r#"{
            "subscription": {
                "limit": 500,
                "requests": 250,
                "renewsAt": "2026-09-14T08:52:30.235Z"
            }
        }"#,
        updated_at(),
    )
    .unwrap();

    assert_eq!(snapshot.windows.len(), 1);
    assert_eq!(snapshot.windows[0].label, "5-hour");
    assert!((snapshot.windows[0].used_percent - 50.0).abs() < 0.001);
    assert!(snapshot.windows[0].reset_at.is_some());
}

#[test]
fn zero_limit_windows_are_skipped() {
    let snapshot = parse(
        r#"{
            "subscription": {"limit": 0, "requests": 0},
            "freeToolCalls": {"limit": 0, "requests": 0}
        }"#,
        updated_at(),
    );

    assert!(matches!(snapshot, Err(SyntheticError::NoUsageData)));
}

#[test]
fn status_mapping_separates_reauth_from_transient_failures() {
    use reqwest::StatusCode;
    assert!(matches!(
        status_error(StatusCode::UNAUTHORIZED),
        Some(SyntheticError::LoginRequired)
    ));
    assert!(matches!(
        status_error(StatusCode::FORBIDDEN),
        Some(SyntheticError::LoginRequired)
    ));
    assert!(matches!(
        status_error(StatusCode::BAD_GATEWAY),
        Some(SyntheticError::UsageHttp { status: 502 })
    ));
    assert!(status_error(StatusCode::OK).is_none());
    assert!(status_error(StatusCode::NOT_FOUND).is_none());
}

#[test]
fn rolling_limit_without_max_falls_back_to_subscription() {
    let snapshot = parse(
        r#"{
            "rollingFiveHourLimit": {"remaining": 5},
            "subscription": {"limit": 100, "requests": 40}
        }"#,
        updated_at(),
    )
    .unwrap();
    assert!((snapshot.windows[0].used_percent - 40.0).abs() < 0.001);
}

#[test]
fn weekly_window_survives_without_credit_strings() {
    let snapshot = parse(
        r#"{"weeklyTokenLimit": {"percentRemaining": 75.0}}"#,
        updated_at(),
    )
    .unwrap();
    assert_eq!(snapshot.windows[0].label, "Weekly credits");
    assert!((snapshot.windows[0].used_percent - 25.0).abs() < 0.001);
    assert!(snapshot.provider_cost.is_none());
}

#[test]
fn rejects_invalid_json() {
    let result = parse("not-json", updated_at());

    assert!(matches!(result, Err(SyntheticError::DecodeUsage(_))));
}

#[test]
fn clamps_impossible_remaining_values() {
    let snapshot = parse(
        r#"{
            "rollingFiveHourLimit": {
                "nextTickAt": "2026-09-14T04:00:08.000Z",
                "remaining": 1400,
                "max": 1250
            }
        }"#,
        updated_at(),
    )
    .unwrap();

    assert_eq!(snapshot.windows[0].used_percent, 0.0);
}

#[test]
fn regeneration_tick_matches_window_durations() {
    assert_eq!(
        regeneration_tick_for(Some(FIVE_HOUR_SECONDS)),
        Some(crate::model::RegenerationTick {
            interval_seconds: 900,
            fraction: 0.05,
        })
    );
    assert_eq!(
        regeneration_tick_for(Some(WEEK_SECONDS)),
        Some(crate::model::RegenerationTick {
            interval_seconds: 12_120,
            fraction: 0.02,
        })
    );
    assert_eq!(regeneration_tick_for(Some(HOUR_SECONDS)), None);
    assert_eq!(regeneration_tick_for(None), None);
}

#[test]
fn sync_managed_accounts_filters_empty_sources() {
    let now = Utc::now();
    let mut config = Config {
        synthetic_managed_accounts: vec![
            ManagedSyntheticAccountConfig {
                id: "synthetic-1".to_string(),
                label: "Configured".to_string(),
                api_key_source: "stored".to_string(),
                created_at: now,
                updated_at: now,
                last_authenticated_at: None,
            },
            ManagedSyntheticAccountConfig {
                id: "synthetic-2".to_string(),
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
    assert_eq!(config.synthetic_managed_accounts.len(), 1);
    assert_eq!(config.synthetic_managed_accounts[0].id, "synthetic-1");
}
