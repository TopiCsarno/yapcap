// SPDX-License-Identifier: MPL-2.0

use crate::config::{Config, ManagedVibeAccountConfig};
use crate::key_authentication::{
    KeyAuthenticationAdapter, KeyAuthenticationTarget, prepare as prepare_key_authentication,
    prepare_for_reauth as prepare_key_authentication_for_reauth,
};
use crate::providers::vibe::{MISTRAL_API_KEY_ENV, storage};
use chrono::{DateTime, Utc};

pub use crate::key_authentication::{
    KeyAuthenticationEvent as VibeLoginEvent, KeyAuthenticationState as VibeLoginState,
    KeyAuthenticationStatus as VibeLoginStatus,
};

pub(crate) struct VibeKeyAuthentication;

impl KeyAuthenticationAdapter for VibeKeyAuthentication {
    type Account = ManagedVibeAccountConfig;

    fn new_account_id() -> String {
        format!(
            "vibe-{}",
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        )
    }

    fn find_account(config: &Config, account_id: &str) -> Result<KeyAuthenticationTarget, String> {
        config
            .vibe_managed_accounts
            .iter()
            .find(|account| account.id == account_id)
            .map(|account| KeyAuthenticationTarget {
                id: account.id.clone(),
                label: account.label.clone(),
                created_at: account.created_at,
            })
            .ok_or_else(|| "Mistral Vibe account not found".to_string())
    }

    fn discover_api_key() -> Option<String> {
        std::env::var(MISTRAL_API_KEY_ENV)
            .ok()
            .filter(|api_key| !api_key.is_empty())
    }

    fn empty_key_error() -> String {
        "API key is required".to_string()
    }

    fn validate(
        config: &Config,
        account_id: &str,
        label: &str,
        api_key: &str,
    ) -> Result<(), String> {
        if label.trim().is_empty() {
            return Err("Account name is required".to_string());
        }
        if config
            .vibe_managed_accounts
            .iter()
            .any(|account| account.id != account_id && account.label == label)
        {
            return Err("An account with this name already exists".to_string());
        }
        if config.vibe_managed_accounts.iter().any(|account| {
            account.id != account_id
                && storage::load_api_key(&account.id)
                    .ok()
                    .is_some_and(|stored_key| stored_key == api_key)
        }) {
            return Err("An account with this API key already exists".to_string());
        }
        Ok(())
    }

    fn build_account(
        account_id: String,
        label: String,
        created_at: DateTime<Utc>,
        authenticated_at: DateTime<Utc>,
    ) -> Self::Account {
        let api_key_source = std::env::var(MISTRAL_API_KEY_ENV)
            .ok()
            .filter(|key| !key.is_empty())
            .map_or("stored", |_| "env:MISTRAL_API_KEY");
        ManagedVibeAccountConfig {
            id: account_id,
            label,
            api_key_source: api_key_source.to_string(),
            created_at,
            updated_at: authenticated_at,
            last_authenticated_at: Some(authenticated_at),
        }
    }

    fn persist(account: &Self::Account, api_key: &str) -> Result<(), String> {
        storage::write_api_key(&account.id, api_key)
            .map_err(|error| format!("Failed to save Mistral Vibe API key: {error}"))
    }
}

pub fn prepare() -> VibeLoginState {
    prepare_key_authentication::<VibeKeyAuthentication>()
}

pub fn prepare_for_reauth(config: Config, account_id: &str) -> Result<VibeLoginState, String> {
    prepare_key_authentication_for_reauth::<VibeKeyAuthentication>(&config, account_id)
}

pub(crate) fn save(
    config: &Config,
    state: &mut VibeLoginState,
) -> Result<ManagedVibeAccountConfig, String> {
    state.save::<VibeKeyAuthentication>(config)
}
