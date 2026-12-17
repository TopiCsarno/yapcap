// SPDX-License-Identifier: MPL-2.0

use super::*;
use chrono::TimeZone;
use reqwest::StatusCode;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const SUBSCRIPTION_FIXTURE: &str =
    include_str!("../../../fixtures/vibe/subscription_response.json");
const BUDGET_FIXTURE: &str = include_str!("../../../fixtures/vibe/budget_response.json");

#[test]
fn parse_fixtures_renders_monthly_window_and_plan() {
    let subscription: VibeSubscriptionResponse =
        serde_json::from_str(SUBSCRIPTION_FIXTURE).unwrap();
    let budget: VibeBudgetResponse = serde_json::from_str(BUDGET_FIXTURE).unwrap();

    let snapshot = parse(Some(&subscription), &budget, Utc::now()).unwrap();

    assert_eq!(snapshot.provider, ProviderId::Vibe);
    assert_eq!(snapshot.windows.len(), 1);
    assert_eq!(snapshot.windows[0].label, "Monthly");
    assert!((snapshot.windows[0].used_percent - 41.5).abs() < 0.001);
    assert_eq!(snapshot.identity.plan.as_deref(), Some("Pro"));
    assert_eq!(
        snapshot.windows[0].reset_at,
        Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).single()
    );
    assert_eq!(
        snapshot.windows[0].reset_description.as_deref(),
        Some("2026-12-01T00:00:00+00:00")
    );
}

#[test]
fn parse_without_subscription_leaves_plan_none() {
    let budget: VibeBudgetResponse = serde_json::from_str(BUDGET_FIXTURE).unwrap();

    let snapshot = parse(None, &budget, Utc::now()).unwrap();

    assert_eq!(snapshot.identity.plan, None);
    assert_eq!(snapshot.windows.len(), 1);
}

#[test]
fn parse_without_positive_initial_budget_reports_no_usage_data() {
    let missing = VibeBudgetResponse { vibe_budget: None };
    assert!(matches!(
        parse(None, &missing, Utc::now()),
        Err(VibeError::NoUsageData)
    ));

    for initial_budget in [0.0, -5.0] {
        let budget = VibeBudgetResponse {
            vibe_budget: Some(VibeBudgetDetail {
                usage_percentage: 0.0,
                initial_budget,
                reset_at: Some("2026-12-01T00:00:00Z".to_string()),
            }),
        };
        assert!(matches!(
            parse(None, &budget, Utc::now()),
            Err(VibeError::NoUsageData)
        ));
    }
}

#[test]
fn parse_clamps_percentages_and_normalizes_reset_description() {
    let budget = VibeBudgetResponse {
        vibe_budget: Some(VibeBudgetDetail {
            usage_percentage: 130.0,
            initial_budget: 25.0,
            reset_at: Some("2026-12-01T02:00:00+02:00".to_string()),
        }),
    };

    let snapshot = parse(None, &budget, Utc::now()).unwrap();

    assert_eq!(snapshot.windows[0].used_percent, 100.0);
    assert_eq!(
        snapshot.windows[0].reset_description.as_deref(),
        Some("2026-12-01T00:00:00+00:00")
    );

    let invalid_reset = VibeBudgetResponse {
        vibe_budget: Some(VibeBudgetDetail {
            usage_percentage: 10.0,
            initial_budget: 25.0,
            reset_at: Some("not-a-timestamp".to_string()),
        }),
    };
    let snapshot = parse(None, &invalid_reset, Utc::now()).unwrap();
    assert_eq!(snapshot.windows[0].reset_at, None);
    assert_eq!(snapshot.windows[0].reset_description, None);
}

#[test]
fn status_error_separates_reauth_permission_missing_and_transient_statuses() {
    assert!(status_error(StatusCode::OK, None).is_none());

    let unauthorized = status_error(StatusCode::UNAUTHORIZED, None).unwrap();
    assert!(matches!(unauthorized, VibeError::LoginRequired));
    assert!(unauthorized.requires_user_action());
    assert!(!unauthorized.is_transient());

    let forbidden = status_error(StatusCode::FORBIDDEN, None).unwrap();
    assert!(matches!(forbidden, VibeError::BudgetPermissionRequired));
    assert!(!forbidden.requires_user_action());
    assert!(!forbidden.is_transient());
    assert!(forbidden.to_string().contains("see_org_inference_usage"));

    let not_found = status_error(StatusCode::NOT_FOUND, None).unwrap();
    assert!(matches!(not_found, VibeError::NoUsageData));
    assert!(!not_found.requires_user_action());
    assert!(!not_found.is_transient());

    let rate_limited = status_error(StatusCode::TOO_MANY_REQUESTS, Some(45)).unwrap();
    assert!(matches!(
        rate_limited,
        VibeError::RateLimited {
            retry_after_secs: Some(45)
        }
    ));
    assert!(!rate_limited.requires_user_action());
    assert!(rate_limited.is_transient());
    assert_eq!(rate_limited.rate_limit_retry_after_secs(), Some(45));

    for code in [
        StatusCode::INTERNAL_SERVER_ERROR,
        StatusCode::SERVICE_UNAVAILABLE,
    ] {
        let server_err = status_error(code, None).unwrap();
        assert!(matches!(
            server_err,
            VibeError::UsageHttp { status } if status == code.as_u16()
        ));
        assert!(!server_err.requires_user_action());
        assert!(server_err.is_transient());
    }
}

async fn mock_billing_server(
    subscription_response: (u16, &'static str),
    budget_response: (u16, &'static str, Option<u64>),
) -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let address = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = vec![0; 4096];
            let read_len = stream.read(&mut buffer).await.unwrap();
            let request = String::from_utf8_lossy(&buffer[..read_len]);
            let (status, body, retry_after) = if request.contains("GET /v1/billing/subscription ") {
                (subscription_response.0, subscription_response.1, None)
            } else {
                budget_response
            };
            let retry_header = retry_after
                .map(|secs| format!("retry-after: {secs}\r\n"))
                .unwrap_or_default();
            let response = format!(
                "HTTP/1.1 {status} status\r\ncontent-type: application/json\r\n{retry_header}content-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        }
    });
    (format!("http://{address}/v1"), handle)
}

#[tokio::test]
async fn fetch_at_keeps_budget_when_subscription_fails() {
    let (base, handle) = mock_billing_server((500, "{}"), (200, BUDGET_FIXTURE, None)).await;

    let snapshot = fetch_at(&reqwest::Client::new(), &base, "test-key")
        .await
        .unwrap();
    handle.await.unwrap();

    assert_eq!(snapshot.identity.plan, None);
    assert!((snapshot.windows[0].used_percent - 41.5).abs() < 0.001);
}

#[tokio::test]
async fn fetch_at_maps_budget_forbidden_to_permission_error() {
    let (base, handle) = mock_billing_server((200, SUBSCRIPTION_FIXTURE), (403, "{}", None)).await;

    let error = fetch_at(&reqwest::Client::new(), &base, "test-key")
        .await
        .unwrap_err();
    handle.await.unwrap();

    assert!(matches!(error, VibeError::BudgetPermissionRequired));
    assert!(!error.requires_user_action());
}

#[tokio::test]
async fn fetch_at_maps_budget_rate_limit_with_retry_after() {
    let (base, handle) =
        mock_billing_server((200, SUBSCRIPTION_FIXTURE), (429, "{}", Some(30))).await;

    let error = fetch_at(&reqwest::Client::new(), &base, "test-key")
        .await
        .unwrap_err();
    handle.await.unwrap();

    assert!(matches!(
        error,
        VibeError::RateLimited {
            retry_after_secs: Some(30)
        }
    ));
}

#[test]
fn dotenv_parser_supports_export_quotes_and_inline_comments() {
    let content = "\
        # comment\n\
        OTHER_KEY=ignored\n\
        export MISTRAL_API_KEY=\"quoted-key\" # trailing comment\n\
        MISTRAL_API_KEY=second-key\n";
    assert_eq!(
        dotenv::parse_dotenv_key(content, MISTRAL_API_KEY_ENV).as_deref(),
        Some("quoted-key")
    );
    assert_eq!(
        dotenv::parse_dotenv_key("MISTRAL_API_KEY=plain-key # note", MISTRAL_API_KEY_ENV)
            .as_deref(),
        Some("plain-key")
    );
    assert_eq!(
        dotenv::parse_dotenv_key("MISTRAL_API_KEY='single\\'quote'", MISTRAL_API_KEY_ENV)
            .as_deref(),
        Some("single'quote")
    );
}

#[test]
fn sync_managed_accounts_filters_empty_sources() {
    let mut config = Config {
        vibe_managed_accounts: vec![
            ManagedVibeAccountConfig {
                id: "vibe-1".to_string(),
                label: "Test".to_string(),
                api_key_source: "stored".to_string(),
                created_at: Utc::now(),
                updated_at: Utc::now(),
                last_authenticated_at: None,
            },
            ManagedVibeAccountConfig {
                id: "vibe-2".to_string(),
                label: "Empty".to_string(),
                api_key_source: String::new(),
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
