// SPDX-License-Identifier: MPL-2.0

use crate::config::Config;
use crate::model::{AccountSelectionStatus, AppState, AuthState, ProviderId};
use crate::providers::registry;
use chrono::Utc;

pub(in crate::app) fn provider_refresh_due(
    config: &Config,
    state: &AppState,
    provider: ProviderId,
) -> bool {
    let Some(entry) = state
        .provider(provider)
        .filter(|entry| entry.enabled && !entry.is_refreshing)
    else {
        return false;
    };
    let candidate_ids = eligible_refresh_account_ids(config, provider, state, false);
    if candidate_ids.is_empty() {
        return false;
    }
    let singleton_adoption =
        config.selected_account_ids(provider).is_empty() && candidate_ids.len() == 1;
    if entry.account_status != AccountSelectionStatus::Ready
        && !includes_flagged_account(config, provider, &candidate_ids)
        && !singleton_adoption
    {
        return false;
    }

    let interval = chrono::Duration::seconds(
        config
            .refresh_interval_seconds
            .min(i64::MAX as u64)
            .cast_signed(),
    );
    let now = Utc::now();
    candidate_ids.iter().any(|account_id| {
        let Some(account) = state.account(provider, account_id) else {
            return true;
        };
        account
            .last_success_at
            .is_none_or(|last_success_at| now - last_success_at >= interval)
    })
}

pub(in crate::app) fn eligible_refresh_account_ids(
    config: &Config,
    provider: ProviderId,
    state: &AppState,
    force: bool,
) -> Vec<String> {
    let configured_ids = refresh_account_ids(
        config.selected_account_ids(provider),
        config.panel_account_ids(provider),
    );
    let discovered = registry::discover_accounts(provider, config);
    let candidate_ids = if !configured_ids.is_empty() {
        configured_ids
    } else if discovered.len() == 1 {
        vec![discovered[0].account_id.clone()]
    } else {
        Vec::new()
    };
    let accounts = state.accounts_for(provider);

    candidate_ids
        .into_iter()
        .filter(|id| {
            discovered.iter().any(|account| account.account_id == *id)
                && !accounts.iter().any(|account| {
                    &account.account_id == id
                        && ((!force && account.is_backing_off())
                            || account.auth_state == AuthState::ActionRequired)
                })
        })
        .collect()
}

pub(in crate::app) fn includes_flagged_account(
    config: &Config,
    provider: ProviderId,
    account_ids: &[String],
) -> bool {
    config
        .panel_account_ids(provider)
        .iter()
        .any(|id| account_ids.contains(id))
}

pub(super) fn refresh_account_ids(selected_ids: &[String], panel_ids: &[String]) -> Vec<String> {
    selected_ids
        .iter()
        .chain(panel_ids)
        .fold(Vec::new(), |mut ids, account_id| {
            if !ids.contains(account_id) {
                ids.push(account_id.clone());
            }
            ids
        })
}
