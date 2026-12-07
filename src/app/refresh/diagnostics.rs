// SPDX-License-Identifier: MPL-2.0

use crate::model::{
    AccountSelectionStatus, AppState, AuthState, ProviderAccountRuntimeState, ProviderId,
    ProviderRuntimeState,
};

struct RefreshSkipDiagnostics {
    account_status: &'static str,
    selected_account_count: usize,
    stored_account_count: usize,
    action_required_account_count: usize,
    deferred_account_count: usize,
    provider_error: Option<String>,
}

impl RefreshSkipDiagnostics {
    fn for_provider(state: &AppState, provider: ProviderId) -> Self {
        let provider_state = state.provider(provider);
        let accounts = state.accounts_for(provider);
        Self {
            account_status: provider_state
                .map(|entry| account_status_label(&entry.account_status))
                .unwrap_or("missing_provider_state"),
            selected_account_count: provider_state
                .map(|entry| entry.selected_account_ids.len())
                .unwrap_or_default(),
            stored_account_count: accounts.len(),
            action_required_account_count: accounts
                .iter()
                .filter(|account| account.auth_state == AuthState::ActionRequired)
                .count(),
            deferred_account_count: accounts
                .iter()
                .filter(|account| account.is_backing_off())
                .count(),
            provider_error: provider_state.and_then(|entry| entry.error.clone()),
        }
    }

    fn not_ready_reason(&self) -> &'static str {
        match self.account_status {
            "login_required" => "login_required",
            "selection_required" => "selection_required",
            "unavailable" => {
                if self.stored_account_count == 0 {
                    "no_accounts"
                } else {
                    "account_unavailable"
                }
            }
            "missing_provider_state" => "missing_provider_state",
            _ => "account_status_not_ready",
        }
    }
}

fn account_status_label(status: &AccountSelectionStatus) -> &'static str {
    match status {
        AccountSelectionStatus::Ready => "ready",
        AccountSelectionStatus::LoginRequired => "login_required",
        AccountSelectionStatus::SelectionRequired => "selection_required",
        AccountSelectionStatus::Unavailable => "unavailable",
    }
}

pub(super) fn log_skipped_refresh(
    state: &AppState,
    provider: ProviderId,
    enabled: bool,
    already_refreshing: bool,
) {
    let diagnostics = RefreshSkipDiagnostics::for_provider(state, provider);
    if !enabled {
        tracing::info!(
            provider = provider.label(),
            skip_reason = "disabled",
            "provider refresh skipped because provider is disabled"
        );
    } else if already_refreshing {
        tracing::info!(
            provider = provider.label(),
            skip_reason = "already_refreshing",
            account_status = diagnostics.account_status,
            selected_account_count = diagnostics.selected_account_count,
            stored_account_count = diagnostics.stored_account_count,
            "provider refresh skipped because provider is already refreshing"
        );
    } else {
        log_not_ready(provider, &diagnostics);
    }
}

fn log_not_ready(provider: ProviderId, diagnostics: &RefreshSkipDiagnostics) {
    let skip_reason = diagnostics.not_ready_reason();
    if skip_reason == "login_required" {
        tracing::info!(
            provider = provider.label(),
            skip_reason,
            account_status = diagnostics.account_status,
            selected_account_count = diagnostics.selected_account_count,
            stored_account_count = diagnostics.stored_account_count,
            action_required_account_count = diagnostics.action_required_account_count,
            deferred_account_count = diagnostics.deferred_account_count,
            provider_error = diagnostics.provider_error.as_deref(),
            "provider refresh ignored because provider has no account"
        );
    } else {
        tracing::info!(
            provider = provider.label(),
            skip_reason,
            account_status = diagnostics.account_status,
            selected_account_count = diagnostics.selected_account_count,
            stored_account_count = diagnostics.stored_account_count,
            action_required_account_count = diagnostics.action_required_account_count,
            deferred_account_count = diagnostics.deferred_account_count,
            provider_error = diagnostics.provider_error.as_deref(),
            "provider refresh skipped because selected account state is not ready"
        );
    }
}

pub(super) fn log_action_required_accounts(
    provider: ProviderId,
    accounts: &[ProviderAccountRuntimeState],
) {
    for account in accounts
        .iter()
        .filter(|account| account.auth_state == AuthState::ActionRequired)
    {
        tracing::debug!(
            provider = provider.label(),
            account_id = %account.account_id,
            "skipping refresh for account requiring user action"
        );
    }
}

pub(super) fn log_no_refreshable_accounts(
    provider: ProviderId,
    previous: Option<&ProviderRuntimeState>,
    accounts: &[ProviderAccountRuntimeState],
) {
    tracing::info!(
        provider = provider.label(),
        skip_reason = "no_refreshable_accounts",
        selected_account_count = previous
            .map(|provider| provider.selected_account_ids.len())
            .unwrap_or_default(),
        stored_account_count = accounts.len(),
        action_required_account_count = accounts
            .iter()
            .filter(|account| account.auth_state == AuthState::ActionRequired)
            .count(),
        deferred_account_count = accounts
            .iter()
            .filter(|account| account.is_backing_off())
            .count(),
        "provider refresh skipped because no accounts are refreshable"
    );
}
