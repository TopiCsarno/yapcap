// SPDX-License-Identifier: MPL-2.0

use crate::config::{Config, ManagedVibeAccountConfig};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VibeAccount {
    pub id: String,
    pub label: String,
    pub config_dir: PathBuf,
}

pub fn discover_accounts(config: &Config) -> Vec<VibeAccount> {
    let mut accounts = Vec::new();
    for managed in &config.vibe_managed_accounts {
        let Ok(config_dir) = crate::account_storage::validated_account_dir(
            &crate::config::paths().vibe_accounts_dir,
            &managed.id,
        ) else {
            continue;
        };
        let discovered = VibeAccount {
            id: managed.id.clone(),
            label: managed.label.clone(),
            config_dir,
        };
        accounts.push(discovered);
    }
    accounts
}

pub fn apply_login_account(config: &mut Config, account: ManagedVibeAccountConfig) {
    let account_id = account.id.clone();
    config
        .vibe_managed_accounts
        .retain(|existing| existing.id != account_id);
    config.vibe_managed_accounts.push(account);
}
