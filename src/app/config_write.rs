// SPDX-License-Identifier: MPL-2.0

use super::{AppModel, Config, CosmicConfigEntry, demo_env};
use crate::config::APP_ID;
use crate::refresh_owner;

impl AppModel {
    pub(super) fn write_config(&mut self, f: impl FnOnce(&mut Config)) -> bool {
        if demo_env::is_active() {
            let mut new_config = self.config.clone();
            f(&mut new_config);
            self.config = new_config;
            return true;
        }
        let _lock = self.lock_config_writes();
        let base = crate::config::load_fresh_config(APP_ID).unwrap_or_else(|| self.config.clone());
        let mut new_config = base.clone();
        f(&mut new_config);
        if new_config == base {
            self.config = new_config;
            return true;
        }
        if !self.persist_config_entries(&base, &new_config) {
            return false;
        }
        self.config = new_config;
        true
    }

    fn lock_config_writes(&self) -> Option<refresh_owner::ConfigWriteLock> {
        match refresh_owner::lock_config_writes(&crate::config::paths()) {
            Ok(lock) => Some(lock),
            Err(error) => {
                tracing::warn!(
                    pid = self.process_info.pid,
                    process_id = %self.process_info.id,
                    error = ?error,
                    "failed to lock config for writing; continuing without cross-process lock"
                );
                None
            }
        }
    }

    fn persist_config_entries(&self, base: &Config, new_config: &Config) -> bool {
        let ctx = match crate::config::cosmic_config_context(APP_ID, Config::VERSION) {
            Ok(ctx) => ctx,
            Err(error) => {
                tracing::error!(
                    pid = self.process_info.pid,
                    process_id = %self.process_info.id,
                    owner_status = self.owner_status(),
                    error = ?error,
                    "failed to open config for writing"
                );
                return false;
            }
        };
        if let Err(error) = crate::config::write_changed_config_entries(&ctx, base, new_config) {
            tracing::error!(
                pid = self.process_info.pid,
                process_id = %self.process_info.id,
                owner_status = self.owner_status(),
                error = ?error,
                "failed to write config"
            );
            return false;
        }
        true
    }
}
