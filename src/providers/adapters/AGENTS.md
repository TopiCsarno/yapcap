# Provider Adapters

One `<provider>_adapter.rs` per provider implementing `ProviderAdapter` (see `../interface.rs`); `adapters.rs` registers them in `adapter()` and holds shared helpers. Parsing, endpoints, and credential schemas stay in the provider directory.

## What an adapter owns
- `discover_accounts`: maps the provider module's discovered accounts to `ProviderAccountDescriptor`, picking the action list (`Delete` + `Reauthenticate` by default; Cursor uses `Delete` + `Rescan`; Codex/Copilot add `RestoreFromOpenCode` conditionally; Grok adds `RestoreFromGrok` when `~/.grok/auth.json` is usable) and wrapping the matching `Managed*AccountConfig` into `ProviderAccountHandle`.
- `delete_account`: removes the storage dir plus the config entry and selected id. Claude, Command Code, and every API-key adapter (Kimi, Minimax, Mistral Vibe, OpenCode Go, Zai) return `false` and leave config untouched if storage deletion fails; Antigravity, Codex, Copilot, Cursor, Gemini, and Grok log the failure and still remove the config entry. Cursor removes config entries by email.
- `reconcile_provider_accounts`: calls `reconcile_provider_account_descriptors`, then sets `system_active_account_id` (Copilot and Zai set `None`). Codex also flips accounts with missing/unreadable credentials to `ActionRequired`/`Error`.
- `fetch_account`: matches its own handle variant, else `AppError::InvalidAccountHandle`.
- Overrides: `selection_required_message` (Codex, Kimi, Minimax, Mistral Vibe, Zai), `supports_opencode_import` (Codex, Copilot), `account_label`/`account_status` (Claude; Cursor status), `refresh_account_statuses` (Cursor only).

## `adapters.rs` helpers
- `reconcile_provider_account_descriptors`: prunes state entries and selected ids to valid descriptors, truncates selection to one, auto-selects a sole account, sets `AccountSelectionStatus` (`LoginRequired` with 0 accounts, `SelectionRequired` when none selected), and clears the "Not refreshed yet" placeholder error.
- `*_system_active_account_id`: how the host's own login is mapped to a managed account: files (`~/.codex/auth.json`, `~/.claude.json`, `~/.gemini/google_accounts.json`, `~/.grok/auth.json`, Cursor state DB, `$VIBE_HOME/.env`) or env vars (`MINIMAX_API_KEY`, `KIMI_API_KEY`, `MISTRAL_API_KEY`, OpenCode Go's discovery plus `OPENCODE_API_KEY`/`OPENCODE_GO_API_KEY`).
- `remove_managed_codex_account` / `remove_managed_cursor_account` are the log-and-continue storage removers used by those two adapters.

## When you change X, also update Y
- Capabilities or actions: `../registry/tests.rs` and `../registry/account_facts_tests.rs`.
- A provider's config field names (`<provider>_managed_accounts`, `selected_<provider>_account_ids`): the `delete_account` retain calls here, not just the provider module and `src/config.rs`.

## Tests
Inline tests exist only in `adapters.rs` (every `ProviderId` has an adapter) and `zai_adapter.rs`; contract tests are in `../registry/`. Run `cargo test providers::adapters providers::registry`.
