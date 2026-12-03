// SPDX-License-Identifier: MPL-2.0

use crate::config::Config;
use crate::error::AppError;
use crate::model::{AppState, ProviderId, UsageSnapshot};
use crate::providers::interface::{
    BoxFuture, ProviderAccountDescriptor, ProviderAccountHandle, ProviderAdapter,
    ProviderCapabilities, ProviderLoginKind,
};

pub(super) struct ArizonaAdapter;

impl ProviderAdapter for ArizonaAdapter {
    fn id(&self) -> ProviderId {
        ProviderId::Arizona
    }

    fn login_kind(&self) -> ProviderLoginKind {
        ProviderLoginKind::BrowserDashboard
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            supports_background_status_refresh: false,
            requires_auth_prompt_on_auth_failure: false,
        }
    }

    fn discover_accounts(&self, _config: &Config) -> Vec<ProviderAccountDescriptor> {
        Vec::new()
    }

    fn sync_managed_accounts(&self, _config: &mut Config) -> bool {
        false
    }

    fn delete_account(&self, _account_id: &str, _config: &mut Config) -> bool {
        false
    }

    fn reconcile_provider_accounts(&self, _config: &Config, _state: &mut AppState) {}

    fn fetch_account<'a>(
        &self,
        _handle: &'a ProviderAccountHandle,
        _client: &'a reqwest::Client,
    ) -> BoxFuture<'a, Result<UsageSnapshot, AppError>> {
        Box::pin(async {
            Err(AppError::InvalidAccountHandle {
                provider: ProviderId::Arizona,
            })
        })
    }
}
