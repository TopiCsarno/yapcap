// SPDX-License-Identifier: MPL-2.0

mod diagnostics;
mod eligibility;
#[cfg(test)]
mod tests;

use self::diagnostics::{
    log_action_required_accounts, log_no_refreshable_accounts, log_skipped_refresh,
};
pub(super) use self::eligibility::{
    eligible_refresh_account_ids, includes_flagged_account, provider_refresh_due,
};
use crate::app::Message;
use crate::config::Config;
use crate::demo_env;
use crate::model::{AccountSelectionStatus, AppState, ProviderId};
use crate::providers::registry;
use crate::runtime::{self, RefreshProcessContext};
use cosmic::app::Task;

pub(super) fn reconcile_host_active_accounts(config: &Config, state: &mut AppState) {
    if demo_env::is_active() {
        return;
    }
    for provider in ProviderId::ALL {
        if let Some(provider_state) = state.provider_mut(provider) {
            provider_state.system_active_account_id =
                registry::system_active_account_id(provider, config);
        }
    }
}

pub(super) fn refresh_provider_task_for_process(
    config: &Config,
    state: &AppState,
    provider: ProviderId,
    process: Option<RefreshProcessContext>,
    batch_token: u64,
    account_ids: Vec<String>,
) -> Task<Message> {
    if demo_env::is_active() {
        return Task::none();
    }
    tracing::info!(
        process_id = process
            .as_ref()
            .map(|process| process.process_id.as_str())
            .unwrap_or("unknown"),
        owner_status = process
            .as_ref()
            .map(|process| process.owner_status)
            .unwrap_or("unknown"),
        provider = provider.label(),
        "provider refresh scheduled"
    );
    let previous = state.provider(provider).cloned();
    let enabled = previous.as_ref().is_some_and(|entry| entry.enabled);
    let already_refreshing = previous.as_ref().is_some_and(|entry| entry.is_refreshing);
    let ready = previous
        .as_ref()
        .is_some_and(|entry| entry.account_status == AccountSelectionStatus::Ready);
    if !enabled || (batch_token == 0 && (!ready || already_refreshing)) {
        log_skipped_refresh(state, provider, enabled, already_refreshing);
        return Task::none();
    }

    let previous_accounts = state
        .accounts_for(provider)
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    log_action_required_accounts(provider, &previous_accounts);
    if account_ids.is_empty() {
        log_no_refreshable_accounts(provider, previous.as_ref(), &previous_accounts);
        return Task::none();
    }

    let tasks = account_ids.into_iter().map(|account_id| {
        let input = runtime::RefreshAccountInput {
            provider,
            enabled,
            account_id,
            batch_token,
            previous: previous.clone(),
            previous_accounts: previous_accounts.clone(),
            process: process.clone(),
        };
        Task::perform(runtime::refresh_account(config.clone(), input), |result| {
            cosmic::Action::App(Message::ProviderRefreshed(Box::new(result)))
        })
    });
    Task::batch(tasks)
}

#[must_use]
pub fn should_refresh_account_statuses(state: &AppState, provider: ProviderId) -> bool {
    state.provider(provider).is_some_and(|entry| entry.enabled)
        && registry::supports_background_status_refresh(provider)
        && !state.accounts_for(provider).is_empty()
}

pub fn refresh_provider_account_statuses_task(
    config: &Config,
    state: &AppState,
    provider: ProviderId,
) -> Task<Message> {
    if !should_refresh_account_statuses(state, provider) {
        return Task::none();
    }

    let config = config.clone();
    let previous_accounts = state
        .accounts_for(provider)
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    Task::perform(
        async move {
            runtime::refresh_provider_account_statuses(provider, config, previous_accounts).await
        },
        move |accounts| {
            cosmic::Action::App(Message::ProviderAccountStatusesRefreshed(
                provider, accounts,
            ))
        },
    )
}
