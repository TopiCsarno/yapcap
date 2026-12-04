// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::account_storage::{NewProviderAccount, ProviderAccountStorage, ProviderAccountTokens};
use crate::providers::interface::ProviderAccountHandle;
use chrono::{Duration, Utc};
use std::path::PathBuf;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

struct MockResponse {
    method: &'static str,
    path: &'static str,
    status: u16,
    body: String,
}

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

async fn server(responses: Vec<MockResponse>) -> (String, tokio::task::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let mut requests = Vec::new();
        for response in responses {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = vec![0; 8192];
            let bytes = stream.read(&mut buffer).await.unwrap();
            let request = String::from_utf8_lossy(&buffer[..bytes]).to_string();
            assert!(request.starts_with(&format!(
                "{} {} HTTP/1.1\r\n",
                response.method, response.path
            )));
            let raw = format!(
                "HTTP/1.1 {} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                response.status,
                response.body.len(),
                response.body
            );
            stream.write_all(raw.as_bytes()).await.unwrap();
            requests.push(request);
        }
        requests
    });
    (format!("http://{addr}"), handle)
}

fn endpoints(base: &str) -> FetchEndpoints {
    FetchEndpoints {
        load_code_assist: format!("{base}/load"),
        retrieve_user_quota: format!("{base}/quota"),
        token: format!("{base}/token"),
    }
}

fn free_quota_body() -> String {
    let weekly = (Utc::now() + Duration::days(6)).to_rfc3339();
    format!(
        r#"{{"groups":[
            {{"displayName":"Gemini Models","buckets":[
                {{"displayName":"Weekly Limit","window":"weekly","remainingFraction":0.947,"resetTime":"{weekly}"}}
            ]}},
            {{"displayName":"Claude and GPT models","buckets":[
                {{"displayName":"Weekly Limit","window":"weekly","remainingFraction":0.938,"resetTime":"{weekly}"}}
            ]}}
        ]}}"#
    )
}

fn quota_body() -> String {
    let weekly = (Utc::now() + Duration::days(6)).to_rfc3339();
    let five = (Utc::now() + Duration::hours(4)).to_rfc3339();
    format!(
        r#"{{"groups":[
            {{"displayName":"Gemini Models","buckets":[
                {{"displayName":"Weekly Limit","window":"weekly","remainingFraction":0.99,"resetTime":"{weekly}"}},
                {{"displayName":"Five Hour Limit","window":"5h","remainingFraction":0.5,"resetTime":"{five}"}}
            ]}},
            {{"displayName":"Claude and GPT models","buckets":[
                {{"displayName":"Weekly Limit","window":"weekly","remainingFraction":1,"resetTime":"{weekly}"}},
                {{"displayName":"Five Hour Limit","window":"5h","remainingFraction":1,"resetTime":"{five}"}}
            ]}}
        ]}}"#
    )
}

fn create_account(
    storage: &ProviderAccountStorage,
    expires_at: chrono::DateTime<Utc>,
) -> (String, PathBuf) {
    let stored = storage
        .create_account(NewProviderAccount {
            provider: ProviderId::Antigravity,
            email: "user@example.com".to_string(),
            provider_account_id: Some("sub-1".to_string()),
            organization_id: None,
            organization_name: None,
            tokens: ProviderAccountTokens {
                access_token: "old-access".to_string(),
                refresh_token: "old-refresh".to_string(),
                expires_at,
                scope: vec!["openid".to_string()],
                token_id: None,
            },
            snapshot: None,
        })
        .unwrap();
    (stored.account_ref.account_id, stored.account_dir)
}

#[test]
fn fetch_builds_four_grouped_windows_with_five_hour_headline() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body: r#"{"currentTier":{"id":"free-tier"}}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 200,
                body: quota_body(),
            },
        ])
        .await;

        let snapshot = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap();

        assert_eq!(snapshot.provider, ProviderId::Antigravity);
        assert_eq!(snapshot.windows.len(), 4);
        assert_eq!(snapshot.identity.plan.as_deref(), Some("Free"));
        assert_eq!(snapshot.identity.email.as_deref(), Some("user@example.com"));
        assert_eq!(snapshot.headline, UsageHeadline(0));
        let requests = handle.await.unwrap();
        assert_eq!(requests.len(), 2);
        assert!(requests[0].contains("\"ideType\":\"ANTIGRAVITY\""));
        assert!(
            requests[0]
                .to_ascii_lowercase()
                .contains("user-agent: antigravity")
        );
        let meta = storage.load_metadata(&account_id).unwrap();
        assert_eq!(meta.antigravity_last_tier_id.as_deref(), Some("free-tier"));
    });
}

#[test]
fn fetch_detects_pro_plan_from_paid_tier_and_sends_cli_user_agent() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
        MockResponse {
            method: "POST",
            path: "/load",
            status: 200,
            body: r#"{"currentTier":{"id":"free-tier"},"paidTier":{"id":"g1-pro-tier"},"cloudaicompanionProject":"superb-project"}"#.to_string(),
        },
        MockResponse {
            method: "POST",
            path: "/quota",
            status: 200,
            body: quota_body(),
        },
    ])
    .await;

        let snapshot = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap();

        assert_eq!(snapshot.identity.plan.as_deref(), Some("Pro"));
        let requests = handle.await.unwrap();
        assert_eq!(requests.len(), 2);
        let expected = format!("user-agent: {USER_AGENT}\r\n");
        for request in &requests {
            assert!(
                request.to_ascii_lowercase().contains(&expected),
                "{request}"
            );
        }
        let meta = storage.load_metadata(&account_id).unwrap();
        assert_eq!(
            meta.antigravity_last_tier_id.as_deref(),
            Some("g1-pro-tier")
        );
    });
}

#[test]
fn fetch_sends_discovered_project_id_to_quota_endpoint() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body:
                    r#"{"currentTier":{"id":"free-tier"},"cloudaicompanionProject":"daring-goods"}"#
                        .to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 200,
                body: free_quota_body(),
            },
        ])
        .await;

        fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap();

        let requests = handle.await.unwrap();
        assert!(requests[1].contains(r#"{"project":"daring-goods"}"#));
    });
}

#[test]
fn fetch_omits_project_when_load_code_assist_returns_none() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body: r#"{"currentTier":{"id":"free-tier"}}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 200,
                body: free_quota_body(),
            },
        ])
        .await;

        fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap();

        let requests = handle.await.unwrap();
        assert!(requests[1].ends_with("{}"));
    });
}

#[test]
fn fetch_free_tier_builds_two_weekly_windows_with_weekly_headline() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body:
                    r#"{"currentTier":{"id":"free-tier"},"cloudaicompanionProject":"daring-goods"}"#
                        .to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 200,
                body: free_quota_body(),
            },
        ])
        .await;

        let snapshot = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap();

        assert_eq!(snapshot.windows.len(), 2);
        assert_eq!(snapshot.windows[0].group.as_deref(), Some("Gemini Models"));
        assert_eq!(
            snapshot.windows[1].group.as_deref(),
            Some("Claude and GPT models")
        );
        assert!(
            snapshot
                .windows
                .iter()
                .all(|window| window.window_seconds == Some(quota::WEEKLY_WINDOW_SECONDS))
        );
        assert_eq!(snapshot.headline, UsageHeadline(0));
        handle.await.unwrap();
    });
}

#[test]
fn fetch_preflight_refreshes_and_persists_tokens() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() - Duration::minutes(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/token",
                status: 200,
                body: r#"{"access_token":"fresh","expires_in":3600,"scope":"openid"}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body: r#"{"currentTier":{"id":"g1-pro-tier"}}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 200,
                body: quota_body(),
            },
        ])
        .await;

        let snapshot = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap();
        assert_eq!(snapshot.identity.plan.as_deref(), Some("Pro"));
        handle.await.unwrap();
        let tokens = storage.load_tokens(&account_id).unwrap();
        assert_eq!(tokens.access_token, "fresh");
        assert_eq!(tokens.refresh_token, "old-refresh");
    });
}

#[test]
fn fetch_reactively_refreshes_on_401_then_retries() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 401,
                body: "{}".to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/token",
                status: 200,
                body: r#"{"access_token":"fresh","expires_in":3600,"scope":"openid"}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body: r#"{"currentTier":{"id":"g1-ultra-tier"}}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 200,
                body: quota_body(),
            },
        ])
        .await;

        let snapshot = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap();
        assert_eq!(snapshot.identity.plan.as_deref(), Some("Ultra"));
        handle.await.unwrap();
        assert_eq!(
            storage.load_tokens(&account_id).unwrap().access_token,
            "fresh"
        );
    });
}

#[test]
fn fetch_second_401_surfaces_unauthorized() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 401,
                body: "{}".to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/token",
                status: 200,
                body: r#"{"access_token":"fresh","expires_in":3600,"scope":"openid"}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/load",
                status: 401,
                body: "{}".to_string(),
            },
        ])
        .await;
        let error = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap_err();
        assert!(matches!(error, AntigravityError::Unauthorized));
        handle.await.unwrap();
    });
}

#[test]
fn fetch_refresh_invalid_grant_is_permanent() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() - Duration::minutes(1));
        let (base, handle) = server(vec![MockResponse {
            method: "POST",
            path: "/token",
            status: 400,
            body: r#"{"error":"invalid_grant"}"#.to_string(),
        }])
        .await;
        let error = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap_err();
        assert!(matches!(
            error,
            AntigravityError::TokenRefreshHttp { status: 400 }
        ));
        assert!(error.requires_user_action());
        handle.await.unwrap();
    });
}

#[test]
fn fetch_empty_groups_is_no_usage_data() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body: r#"{"currentTier":{"id":"free-tier"}}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 200,
                body: r#"{"groups":[]}"#.to_string(),
            },
        ])
        .await;
        let error = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap_err();
        assert!(matches!(error, AntigravityError::NoUsageData));
        handle.await.unwrap();
    });
}

#[test]
fn fetch_quota_5xx_is_transient() {
    let _guard = crate::test_support::env_lock();
    block_on(async {
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body: r#"{"currentTier":{"id":"free-tier"}}"#.to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 503,
                body: "{}".to_string(),
            },
        ])
        .await;
        let error = fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap_err();
        assert!(matches!(error, AntigravityError::QuotaHttp { status: 503 }));
        assert!(error.is_transient());
        handle.await.unwrap();
    });
}

#[test]
fn urls_target_daily_host_by_default_and_follow_override() {
    let mut env = crate::test_support::test_env();
    env.remove(HOST_ENV);
    assert_eq!(
        load_code_assist_url(),
        format!("https://{DEFAULT_HOST}/v1internal:loadCodeAssist")
    );
    assert_eq!(
        retrieve_user_quota_summary_url(),
        format!("https://{DEFAULT_HOST}/v1internal:retrieveUserQuotaSummary")
    );
    env.set(HOST_ENV, " example.test ");
    assert_eq!(
        load_code_assist_url(),
        "https://example.test/v1internal:loadCodeAssist"
    );
    assert_eq!(
        retrieve_user_quota_summary_url(),
        "https://example.test/v1internal:retrieveUserQuotaSummary"
    );
}

#[test]
fn user_agent_defaults_trims_and_rejects_invalid_values() {
    let mut env = crate::test_support::test_env();
    env.remove(USER_AGENT_ENV);
    assert_eq!(user_agent().as_ref(), USER_AGENT);
    env.set(USER_AGENT_ENV, "  antigravity/cli/9.9.9 ");
    assert_eq!(user_agent().as_ref(), "antigravity/cli/9.9.9");
    env.set(USER_AGENT_ENV, "   ");
    assert_eq!(user_agent().as_ref(), USER_AGENT);
    env.set(USER_AGENT_ENV, "bad\nagent");
    assert_eq!(user_agent().as_ref(), USER_AGENT);
}

#[test]
fn fetch_sends_user_agent_override_on_both_requests() {
    block_on(async {
        let mut env = crate::test_support::test_env();
        env.set(USER_AGENT_ENV, " antigravity/cli/9.9.9 ");
        let temp = tempfile::tempdir().unwrap();
        let storage = ProviderAccountStorage::new(temp.path());
        let (account_id, account_dir) = create_account(&storage, Utc::now() + Duration::hours(1));
        let (base, handle) = server(vec![
            MockResponse {
                method: "POST",
                path: "/load",
                status: 200,
                body: r#"{"currentTier":{"id":"free-tier"},"cloudaicompanionProject":"p"}"#
                    .to_string(),
            },
            MockResponse {
                method: "POST",
                path: "/quota",
                status: 200,
                body: quota_body(),
            },
        ])
        .await;

        fetch_at(
            &reqwest::Client::new(),
            &account_id,
            account_dir,
            endpoints(&base),
        )
        .await
        .unwrap();

        let requests = handle.await.unwrap();
        assert_eq!(requests.len(), 2);
        for request in &requests {
            assert!(
                request
                    .to_ascii_lowercase()
                    .contains("user-agent: antigravity/cli/9.9.9\r\n"),
                "{request}"
            );
        }
    });
}

#[test]
fn handle_round_trips_through_provider_account_handle() {
    let now = Utc::now();
    let managed = crate::config::ManagedAntigravityAccountConfig {
        id: "antigravity-test".to_string(),
        label: "user@example.com".to_string(),
        account_root: PathBuf::from("/tmp/tanken/antigravity-test"),
        email: "user@example.com".to_string(),
        sub: "1".to_string(),
        last_tier_id: None,
        created_at: now,
        updated_at: now,
        last_authenticated_at: None,
    };
    let handle = ProviderAccountHandle::Antigravity(managed.clone());
    match handle {
        ProviderAccountHandle::Antigravity(round_tripped) => {
            assert_eq!(round_tripped, managed);
        }
        _ => panic!("expected Antigravity variant"),
    }
}
