// SPDX-License-Identifier: MPL-2.0

use super::{reconcile_provider_account_descriptors, vibe_system_active_account_id};
use crate::account_storage::ProviderAccountStorage;
use crate::config::{Config, paths};
use crate::error::AppError;
use crate::model::{AppState, ProviderId, UsageSnapshot};
use crate::providers::interface::{
    BoxFuture, ProviderAccountAction, ProviderAccountDescriptor, ProviderAccountHandle,
    ProviderAdapter, ProviderCapabilities, ProviderLoginKind,
};
use crate::providers::vibe;

pub(super) struct VibeAdapter;

impl ProviderAdapter for VibeAdapter {
    fn id(&self) -> ProviderId {
        ProviderId::Vibe
    }

    fn login_kind(&self) -> ProviderLoginKind {
        ProviderLoginKind::Vibe
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            supports_background_status_refresh: false,
            requires_auth_prompt_on_auth_failure: false,
        }
    }

    fn selection_required_message(&self) -> Option<String> {
        Some(crate::fl!("vibe-account-select-required"))
    }

    fn discover_accounts(&self, config: &Config) -> Vec<ProviderAccountDescriptor> {
        vibe::discover_accounts(config)
            .into_iter()
            .filter_map(|account| {
                config
                    .vibe_managed_accounts
                    .iter()
                    .find(|managed| managed.id == account.id)
                    .cloned()
                    .map(|managed| ProviderAccountDescriptor {
                        provider: self.id(),
                        account_id: account.id,
                        label: account.label,
                        actions: vec![
                            ProviderAccountAction::Delete,
                            ProviderAccountAction::Reauthenticate,
                        ],
                        handle: ProviderAccountHandle::Vibe(managed),
                    })
            })
            .collect()
    }

    fn sync_managed_accounts(&self, config: &mut Config) -> bool {
        vibe::sync_managed_accounts(config)
    }

    fn delete_account(&self, account_id: &str, config: &mut Config) -> bool {
        if !config
            .vibe_managed_accounts
            .iter()
            .any(|a| a.id == account_id)
        {
            return false;
        }
        if ProviderAccountStorage::new(paths().vibe_accounts_dir)
            .delete_account(account_id)
            .is_err()
        {
            return false;
        }
        config.vibe_managed_accounts.retain(|a| a.id != account_id);
        config
            .selected_vibe_account_ids
            .retain(|id| id != account_id);
        true
    }

    fn reconcile_provider_accounts(&self, config: &Config, state: &mut AppState) {
        let accounts = self.discover_accounts(config);
        reconcile_provider_account_descriptors(self.id(), config, state, &accounts);
        if let Some(provider_state) = state.provider_mut(ProviderId::Vibe) {
            provider_state.system_active_account_id = self.system_active_account_id(config);
        }
    }

    fn system_active_account_id(&self, config: &Config) -> Option<String> {
        vibe_system_active_account_id(&config.vibe_managed_accounts)
    }

    fn fetch_account<'a>(
        &self,
        handle: &'a ProviderAccountHandle,
        client: &'a reqwest::Client,
    ) -> BoxFuture<'a, crate::error::Result<UsageSnapshot, AppError>> {
        let provider = self.id();
        Box::pin(async move {
            match handle {
                ProviderAccountHandle::Vibe(account) => {
                    vibe::fetch(client, account).await.map_err(AppError::from)
                }
                _ => Err(AppError::InvalidAccountHandle { provider }),
            }
        })
    }
}
