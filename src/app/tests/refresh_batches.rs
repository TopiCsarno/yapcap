use super::*;
use crate::app::refresh::provider_refresh_due;
use crate::app::refresh_scheduling::{ProviderRefreshBatch, SharedRefreshEvaluationLog};

#[test]
fn shared_refresh_evaluation_lists_unique_requesters() {
    let mut control = SharedControlState::default();
    control.upsert_request(refresh_request(ProviderId::Codex, "process-a"));
    control.upsert_request(refresh_request(ProviderId::Claude, "process-b"));
    control.upsert_request(refresh_request(ProviderId::Cursor, "process-a"));

    let evaluation = SharedRefreshEvaluationLog::from_requests(&control);

    assert_eq!(evaluation.requesters(), "process-a,process-b");
}

#[test]
fn provider_refresh_completion_consumes_shared_control_request() {
    let _env = crate::test_support::test_env();
    let owner = refresh_owner("owner-consume-request");
    let mut app = test_app(Some(owner));
    ready_configured_copilot_provider(&mut app);
    app.shared_control = control_request(ProviderId::Codex);
    app.refresh_batches.push(ProviderRefreshBatch {
        provider: ProviderId::Codex,
        token: 1,
        started_at: Utc::now(),
        pending_account_ids: vec!["default".to_string()],
        request: app.shared_control.requests.first().cloned(),
    });
    app.state.begin_provider_refresh(ProviderId::Codex);
    let provider = ProviderRuntimeState {
        provider: ProviderId::Codex,
        enabled: true,
        selected_account_ids: vec!["default".to_string()],
        active_account_id: Some("default".to_string()),
        system_active_account_id: None,
        account_status: AccountSelectionStatus::Ready,
        is_refreshing: false,
        refresh_started_at: None,
        legacy_display_snapshot: None,
        error: None,
    };

    let _task = app.handle_message(Message::ProviderRefreshed(Box::new(
        crate::runtime::ProviderRefreshResult {
            batch_token: 1,
            account_id: "default".to_string(),
            provider,
            accounts: Vec::new(),
        },
    )));

    assert!(app.shared_control.requests.is_empty());
}

#[test]
fn refresh_outcomes_merge_without_reverting_newer_radio_selection() {
    let _env = crate::test_support::test_env();
    let mut app = test_app(None);
    ready_two_copilot_accounts(&mut app);
    begin_test_batch(&mut app, 1, &["a", "b"]);

    let _ = app.handle_message(Message::ToggleAccountSelection(
        ProviderId::Copilot,
        "b".to_string(),
    ));
    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(refresh_result(
        &app,
        1,
        "a",
        "refreshed-a",
    ))));
    assert_eq!(app.config.selected_copilot_account_ids, ["b"]);
    assert_eq!(
        app.state
            .active_account(ProviderId::Copilot)
            .unwrap()
            .account_id,
        "b"
    );
    assert!(
        app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .is_refreshing
    );

    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(refresh_result(
        &app,
        1,
        "b",
        "refreshed-b",
    ))));
    assert_eq!(app.config.selected_copilot_account_ids, ["b"]);
    assert_eq!(
        app.state.account(ProviderId::Copilot, "a").unwrap().label,
        "refreshed-a"
    );
    assert_eq!(
        app.state.account(ProviderId::Copilot, "b").unwrap().label,
        "refreshed-b"
    );
    assert!(
        !app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .is_refreshing
    );
}

#[test]
fn reverse_refresh_outcomes_preserve_newer_radio_selection() {
    let _env = crate::test_support::test_env();
    let mut app = test_app(None);
    ready_two_copilot_accounts(&mut app);
    begin_test_batch(&mut app, 1, &["a", "b"]);

    let _ = app.handle_message(Message::ToggleAccountSelection(
        ProviderId::Copilot,
        "b".to_string(),
    ));
    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(refresh_result(
        &app,
        1,
        "b",
        "refreshed-b",
    ))));
    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(refresh_result(
        &app,
        1,
        "a",
        "refreshed-a",
    ))));

    assert_eq!(app.config.selected_copilot_account_ids, ["b"]);
    assert_eq!(
        app.state
            .active_account(ProviderId::Copilot)
            .unwrap()
            .account_id,
        "b"
    );
    assert_eq!(
        app.state.account(ProviderId::Copilot, "a").unwrap().label,
        "refreshed-a"
    );
    assert_eq!(
        app.state.account(ProviderId::Copilot, "b").unwrap().label,
        "refreshed-b"
    );
}

#[test]
fn refresh_batch_ignores_duplicate_and_stale_outcomes() {
    let _env = crate::test_support::test_env();
    let mut app = test_app(None);
    ready_two_copilot_accounts(&mut app);
    begin_test_batch(&mut app, 1, &["a", "b"]);
    let started_at = app
        .state
        .provider(ProviderId::Copilot)
        .unwrap()
        .refresh_started_at;

    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(refresh_result(
        &app, 1, "a", "first",
    ))));
    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(refresh_result(
        &app,
        1,
        "a",
        "duplicate",
    ))));
    assert_eq!(
        app.state.account(ProviderId::Copilot, "a").unwrap().label,
        "first"
    );
    assert_eq!(
        app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .refresh_started_at,
        started_at
    );
    assert!(
        app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .is_refreshing
    );

    app.state.finish_provider_refresh(ProviderId::Copilot);
    let _ = app.terminate_refresh_batch(ProviderId::Copilot);
    begin_test_batch(&mut app, 2, &["b"]);
    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(refresh_result(
        &app, 1, "b", "late",
    ))));
    assert_eq!(
        app.state.account(ProviderId::Copilot, "b").unwrap().label,
        "b"
    );
    assert!(
        app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .is_refreshing
    );
}

#[test]
fn owner_shared_runtime_update_restores_local_batch_marker_and_blocks_rescheduling() {
    let _env = crate::test_support::test_env();
    let owner = refresh_owner("owner-local-batch-marker");
    let mut app = test_app(Some(owner));
    ready_two_copilot_accounts(&mut app);
    begin_test_batch(&mut app, 1, &["a", "b"]);
    let started_at = app
        .state
        .provider(ProviderId::Copilot)
        .unwrap()
        .refresh_started_at;
    let mut incoming = app.state.clone();
    incoming
        .provider_mut(ProviderId::Copilot)
        .unwrap()
        .is_refreshing = false;
    incoming
        .provider_mut(ProviderId::Copilot)
        .unwrap()
        .refresh_started_at = None;

    let _ = app.handle_message(Message::UpdateSharedRuntime(
        Box::new(SharedRuntimeState::new(incoming, 1)),
        vec!["app_state"],
    ));
    let task = app.handle_message(Message::UpdateSharedControl(
        Box::new(control_request(ProviderId::Copilot)),
        vec!["requests"],
    ));

    assert_eq!(task.units(), 0);
    assert!(
        app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .is_refreshing
    );
    assert_eq!(
        app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .refresh_started_at,
        started_at
    );
    assert_eq!(app.refresh_batches.len(), 1);
    assert_eq!(app.shared_control.requests.len(), 1);
}

#[test]
fn flagged_candidate_refreshes_when_radio_state_is_login_required() {
    let _env = crate::test_support::test_env();
    let owner = refresh_owner("flagged-login-required-refresh");
    let mut app = test_app(Some(owner));
    ready_two_copilot_accounts(&mut app);
    app.config.panel_copilot_account_ids = vec!["b".to_string()];
    app.state
        .provider_mut(ProviderId::Copilot)
        .unwrap()
        .account_status = AccountSelectionStatus::LoginRequired;

    let task = app.automatic_refresh_task();

    assert_eq!(task.units(), 2);
    assert_eq!(app.refresh_batches[0].pending_account_ids, ["a", "b"]);
    assert!(
        app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .is_refreshing
    );
}

#[test]
fn empty_selection_is_adopted_before_refresh_outcomes() {
    let _env = crate::test_support::test_env();
    let owner = refresh_owner("empty-selection-refresh");
    let mut app = test_app(Some(owner));
    app.config.copilot_enablement = crate::config::ProviderEnablement::Enabled;
    app.config.copilot_managed_accounts =
        vec![copilot_account("a", "a"), copilot_account("b", "b")];
    app.config.panel_copilot_account_ids = vec!["a".to_string(), "b".to_string()];
    persist_config(&mut app);
    runtime_reconcile_provider(&app.config, &mut app.state, ProviderId::Copilot);
    assert_eq!(
        app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .account_status,
        AccountSelectionStatus::SelectionRequired
    );

    let task = app.automatic_refresh_task();

    assert!(task.units() > 0);
    assert_eq!(app.config.selected_copilot_account_ids, ["a"]);
    assert_eq!(app.refresh_batches[0].pending_account_ids, ["a", "b"]);
}

#[test]
fn singleton_account_is_adopted_before_dispatch() {
    let _env = crate::test_support::test_env();
    let owner = refresh_owner("singleton-selection-refresh");
    let mut app = test_app(Some(owner));
    app.config.copilot_enablement = crate::config::ProviderEnablement::Enabled;
    app.config.copilot_managed_accounts = vec![copilot_account("only", "only")];
    persist_config(&mut app);
    runtime_reconcile_provider(&app.config, &mut app.state, ProviderId::Copilot);
    app.config.selected_copilot_account_ids.clear();
    app.state
        .provider_mut(ProviderId::Copilot)
        .unwrap()
        .selected_account_ids
        .clear();
    app.state
        .provider_mut(ProviderId::Copilot)
        .unwrap()
        .account_status = AccountSelectionStatus::SelectionRequired;

    let task = app.automatic_refresh_task();

    assert!(task.units() > 0);
    assert_eq!(app.config.selected_copilot_account_ids, ["only"]);
    assert_eq!(app.refresh_batches[0].pending_account_ids, ["only"]);
}

#[test]
fn action_required_flag_does_not_make_a_fresh_selected_account_due() {
    let _env = crate::test_support::test_env();
    let mut app = test_app(None);
    ready_two_copilot_accounts(&mut app);
    app.config.panel_copilot_account_ids = vec!["b".to_string()];
    let selected = app
        .state
        .provider_accounts
        .iter_mut()
        .find(|account| account.provider == ProviderId::Copilot && account.account_id == "a")
        .unwrap();
    selected.last_success_at = Some(Utc::now());
    let flagged = app
        .state
        .provider_accounts
        .iter_mut()
        .find(|account| account.provider == ProviderId::Copilot && account.account_id == "b")
        .unwrap();
    flagged.auth_state = crate::model::AuthState::ActionRequired;
    flagged.last_success_at = None;

    assert!(!provider_refresh_due(
        &app.config,
        &app.state,
        ProviderId::Copilot
    ));
}

fn begin_test_batch(app: &mut AppModel, token: u64, account_ids: &[&str]) {
    let started_at = app
        .state
        .begin_provider_refresh(ProviderId::Copilot)
        .unwrap();
    app.refresh_batches.push(ProviderRefreshBatch {
        provider: ProviderId::Copilot,
        token,
        started_at,
        pending_account_ids: account_ids.iter().map(|id| (*id).to_string()).collect(),
        request: None,
    });
}

fn refresh_result(
    app: &AppModel,
    token: u64,
    account_id: &str,
    label: &str,
) -> crate::runtime::ProviderRefreshResult {
    let mut account = app
        .state
        .account(ProviderId::Copilot, account_id)
        .unwrap()
        .clone();
    account.label = label.to_string();
    crate::runtime::ProviderRefreshResult {
        batch_token: token,
        account_id: account_id.to_string(),
        provider: app.state.provider(ProviderId::Copilot).unwrap().clone(),
        accounts: vec![account],
    }
}

fn attach_shared_request(app: &mut AppModel, provider: ProviderId) {
    app.shared_control = control_request(provider);
    app.refresh_batches[0].request = app.shared_control.requests.first().cloned();
}

#[test]
fn refresh_outcome_for_removed_account_is_dropped_and_batch_completes() {
    let _env = crate::test_support::test_env();
    let mut app = test_app(None);
    ready_two_copilot_accounts(&mut app);
    begin_test_batch(&mut app, 1, &["a", "b"]);
    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(refresh_result(
        &app,
        1,
        "a",
        "refreshed-a",
    ))));
    let late_outcome = refresh_result(&app, 1, "b", "refreshed-b");
    app.config
        .copilot_managed_accounts
        .retain(|account| account.id != "b");

    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(late_outcome)));

    assert_eq!(
        app.state.account(ProviderId::Copilot, "a").unwrap().label,
        "refreshed-a"
    );
    assert_eq!(
        app.state.account(ProviderId::Copilot, "b").unwrap().label,
        "b"
    );
    assert!(app.refresh_batches.is_empty());
    assert!(
        !app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .is_refreshing
    );
}

#[test]
fn stale_refresh_sweep_clears_batch_and_consumes_request_without_redispatch() {
    let _env = crate::test_support::test_env();
    let owner = refresh_owner("owner-stale-batch-sweep");
    let mut app = test_app(Some(owner));
    ready_two_copilot_accounts(&mut app);
    begin_test_batch(&mut app, 1, &["a", "b"]);
    attach_shared_request(&mut app, ProviderId::Copilot);
    let late_outcome = refresh_result(&app, 1, "a", "late");
    app.state
        .provider_mut(ProviderId::Copilot)
        .unwrap()
        .refresh_started_at =
        Some(Utc::now() - chrono::Duration::seconds(crate::runtime::REFRESH_STALE_AFTER_SECS + 1));

    let task = app.automatic_refresh_task();

    assert_eq!(task.units(), 0);
    assert!(app.refresh_batches.is_empty());
    assert!(app.shared_control.requests.is_empty());
    let provider = app.state.provider(ProviderId::Copilot).unwrap();
    assert!(!provider.is_refreshing);
    assert_eq!(provider.error.as_deref(), Some("Refresh timed out"));

    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(late_outcome)));

    assert_eq!(
        app.state.account(ProviderId::Copilot, "a").unwrap().label,
        "a"
    );
    assert!(app.refresh_batches.is_empty());
}

#[test]
fn disabling_provider_clears_inflight_batch_without_redispatch() {
    let _env = crate::test_support::test_env();
    let owner = refresh_owner("owner-disable-inflight-batch");
    let mut app = test_app(Some(owner));
    ready_two_copilot_accounts(&mut app);
    begin_test_batch(&mut app, 1, &["a", "b"]);
    attach_shared_request(&mut app, ProviderId::Copilot);
    let late_outcome = refresh_result(&app, 1, "a", "late");

    let task = app.handle_message(Message::SetProviderEnabled(ProviderId::Copilot, false));

    assert_eq!(task.units(), 0);
    assert!(app.refresh_batches.is_empty());
    assert!(app.shared_control.requests.is_empty());
    let provider = app.state.provider(ProviderId::Copilot).unwrap();
    assert!(!provider.enabled);
    assert!(!provider.is_refreshing);

    let _ = app.handle_message(Message::ProviderRefreshed(Box::new(late_outcome)));

    assert_eq!(
        app.state.account(ProviderId::Copilot, "a").unwrap().label,
        "a"
    );
}

#[test]
fn demo_mode_does_not_start_batches_that_can_never_complete() {
    let mut env = crate::test_support::test_env();
    let owner = refresh_owner("owner-demo-no-batch");
    let mut app = test_app(Some(owner));
    ready_two_copilot_accounts(&mut app);
    env.set("YAPCAP_DEMO", "1");

    let direct = app.schedule_provider_refresh(ProviderId::Copilot, true, None);
    let via_request = app.handle_message(Message::UpdateSharedControl(
        Box::new(control_request(ProviderId::Copilot)),
        vec!["requests"],
    ));

    assert_eq!(direct.units(), 0);
    assert_eq!(via_request.units(), 0);
    assert!(app.refresh_batches.is_empty());
    assert!(app.shared_control.requests.is_empty());
    assert!(
        !app.state
            .provider(ProviderId::Copilot)
            .unwrap()
            .is_refreshing
    );
}
