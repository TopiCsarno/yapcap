// SPDX-License-Identifier: MPL-2.0

use super::Config;
use crate::model::ProviderId;
use cosmic::cosmic_config::{self, ConfigGet, ConfigSet};
use std::collections::HashSet;

impl Config {
    #[must_use]
    pub fn provider_shown_in_panel(&self, provider: ProviderId) -> bool {
        !self.panel_hidden_providers.contains(&provider)
    }

    #[must_use]
    pub fn account_shown_in_panel(
        &self,
        provider: ProviderId,
        account_id: &str,
        active_id: Option<&str>,
    ) -> bool {
        self.provider_shown_in_panel(provider)
            && (active_id == Some(account_id)
                || self
                    .panel_account_ids(provider)
                    .iter()
                    .any(|id| id == account_id))
    }

    #[must_use]
    pub fn panel_account_ids(&self, provider: ProviderId) -> &[String] {
        match provider {
            ProviderId::Codex => &self.panel_codex_account_ids,
            ProviderId::Claude => &self.panel_claude_account_ids,
            ProviderId::Cursor => &self.panel_cursor_account_ids,
            ProviderId::Gemini => &self.panel_gemini_account_ids,
            ProviderId::Copilot => &self.panel_copilot_account_ids,
            ProviderId::Minimax => &self.panel_minimax_account_ids,
            ProviderId::Zai => &self.panel_zai_account_ids,
            ProviderId::Kimi => &self.panel_kimi_account_ids,
            ProviderId::Antigravity => &self.panel_antigravity_account_ids,
            ProviderId::OpenCodeGo => &self.panel_opencode_go_account_ids,
            ProviderId::Grok => &self.panel_grok_account_ids,
            ProviderId::Synthetic => &self.panel_synthetic_account_ids,
            ProviderId::CommandCode => &self.panel_command_code_account_ids,
            ProviderId::OpenRouter => &self.panel_openrouter_account_ids,
        }
    }

    pub fn panel_account_ids_mut(&mut self, provider: ProviderId) -> &mut Vec<String> {
        match provider {
            ProviderId::Codex => &mut self.panel_codex_account_ids,
            ProviderId::Claude => &mut self.panel_claude_account_ids,
            ProviderId::Cursor => &mut self.panel_cursor_account_ids,
            ProviderId::Gemini => &mut self.panel_gemini_account_ids,
            ProviderId::Copilot => &mut self.panel_copilot_account_ids,
            ProviderId::Minimax => &mut self.panel_minimax_account_ids,
            ProviderId::Zai => &mut self.panel_zai_account_ids,
            ProviderId::Kimi => &mut self.panel_kimi_account_ids,
            ProviderId::Antigravity => &mut self.panel_antigravity_account_ids,
            ProviderId::OpenCodeGo => &mut self.panel_opencode_go_account_ids,
            ProviderId::Grok => &mut self.panel_grok_account_ids,
            ProviderId::Synthetic => &mut self.panel_synthetic_account_ids,
            ProviderId::CommandCode => &mut self.panel_command_code_account_ids,
            ProviderId::OpenRouter => &mut self.panel_openrouter_account_ids,
        }
    }
}

pub fn dedupe_account_ids(ids: &mut Vec<String>) -> bool {
    let original_len = ids.len();
    let mut seen = HashSet::with_capacity(original_len);
    ids.retain(|id| seen.insert(id.clone()));
    ids.len() != original_len
}

pub fn migrate_panel_account_flags(context: &cosmic_config::Config, config: &mut Config) -> bool {
    let mut migrated = false;
    for provider in ProviderId::ALL {
        let key = panel_account_ids_key(provider);
        if !matches!(
            context.get::<Vec<String>>(key),
            Err(cosmic_config::Error::NotFound | cosmic_config::Error::NoConfigDirectory)
        ) {
            continue;
        }
        let mut account_ids = config.selected_account_ids(provider).to_vec();
        dedupe_account_ids(&mut account_ids);
        if context.set(key, account_ids.clone()).is_ok() {
            *config.panel_account_ids_mut(provider) = account_ids;
            migrated = true;
        }
    }
    migrated
}

pub(super) fn panel_account_ids_key(provider: ProviderId) -> &'static str {
    match provider {
        ProviderId::Codex => "panel_codex_account_ids",
        ProviderId::Claude => "panel_claude_account_ids",
        ProviderId::Cursor => "panel_cursor_account_ids",
        ProviderId::Gemini => "panel_gemini_account_ids",
        ProviderId::Copilot => "panel_copilot_account_ids",
        ProviderId::Minimax => "panel_minimax_account_ids",
        ProviderId::Zai => "panel_zai_account_ids",
        ProviderId::Kimi => "panel_kimi_account_ids",
        ProviderId::Antigravity => "panel_antigravity_account_ids",
        ProviderId::OpenCodeGo => "panel_opencode_go_account_ids",
        ProviderId::Grok => "panel_grok_account_ids",
        ProviderId::Synthetic => "panel_synthetic_account_ids",
        ProviderId::CommandCode => "panel_command_code_account_ids",
        ProviderId::OpenRouter => "panel_openrouter_account_ids",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{APP_ID, cosmic_config_context};
    use cosmic::cosmic_config::CosmicConfigEntry;

    #[test]
    fn panel_account_flags_migrate_selected_ids_when_keys_are_absent() {
        let ctx = cosmic_config_context(APP_ID, Config::VERSION).unwrap();
        let mut config = Config {
            selected_codex_account_ids: vec!["codex-selected".to_string()],
            ..Config::default()
        };

        assert!(migrate_panel_account_flags(&ctx, &mut config));
        assert_eq!(config.panel_codex_account_ids, ["codex-selected"]);
        assert_eq!(
            ctx.get::<Vec<String>>("panel_codex_account_ids").unwrap(),
            ["codex-selected"]
        );
        for provider in ProviderId::ALL {
            assert_eq!(
                ctx.get::<Vec<String>>(panel_account_ids_key(provider))
                    .unwrap(),
                config.panel_account_ids(provider)
            );
        }
    }

    #[test]
    fn panel_account_flags_migration_deduplicates_selected_ids() {
        let ctx = cosmic_config_context(APP_ID, Config::VERSION).unwrap();
        let mut config = Config {
            selected_codex_account_ids: vec!["codex-a".to_string(), "codex-a".to_string()],
            ..Config::default()
        };

        assert!(migrate_panel_account_flags(&ctx, &mut config));
        assert_eq!(config.panel_codex_account_ids, ["codex-a"]);
        assert_eq!(
            ctx.get::<Vec<String>>("panel_codex_account_ids").unwrap(),
            ["codex-a"]
        );
    }

    #[test]
    fn panel_account_flags_migration_preserves_present_empty_lists() {
        let ctx = cosmic_config_context(APP_ID, Config::VERSION).unwrap();
        let mut config = Config::default();
        assert!(migrate_panel_account_flags(&ctx, &mut config));

        config.selected_codex_account_ids = vec!["codex-selected".to_string()];
        config.panel_codex_account_ids.clear();

        assert!(!migrate_panel_account_flags(&ctx, &mut config));
        assert!(config.panel_codex_account_ids.is_empty());
        assert!(
            ctx.get::<Vec<String>>("panel_codex_account_ids")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn missing_panel_account_ids_default_for_existing_config() {
        let mut value = serde_json::to_value(Config::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        for provider in ProviderId::ALL {
            object.remove(panel_account_ids_key(provider));
        }

        let config: Config = serde_json::from_value(value).unwrap();

        for provider in ProviderId::ALL {
            assert!(config.panel_account_ids(provider).is_empty());
        }
    }

    #[test]
    fn every_provider_panel_key_is_persisted_and_applied_from_watcher_updates() {
        let ctx = cosmic_config_context(APP_ID, Config::VERSION).unwrap();
        let old = Config::default();
        let mut new = Config::default();
        for provider in ProviderId::ALL {
            *new.panel_account_ids_mut(provider) = vec![format!("{provider:?}-panel")];
        }

        crate::config::write_changed_config_entries(&ctx, &old, &new).unwrap();

        let mut watched = Config::default();
        for provider in ProviderId::ALL {
            let key = panel_account_ids_key(provider);
            assert_eq!(
                ctx.get::<Vec<String>>(key).unwrap(),
                new.panel_account_ids(provider),
                "{key} was not persisted"
            );
            watched.apply_watcher_update(new.clone(), &[key]);
            assert_eq!(
                watched.panel_account_ids(provider),
                new.panel_account_ids(provider),
                "{key} was not applied from the watcher"
            );
        }
    }

    #[test]
    fn dedupe_account_ids_keeps_first_occurrence_order() {
        let mut ids = ["b", "a", "b", "c", "a"].map(String::from).to_vec();

        assert!(dedupe_account_ids(&mut ids));
        assert_eq!(ids, ["b", "a", "c"]);
        assert!(!dedupe_account_ids(&mut ids));
    }
}
