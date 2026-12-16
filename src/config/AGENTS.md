# Configuration

`src/config.rs` (parent) defines `Config` (`#[version = 600]`), `APP_ID` (`io.github.TopiCsarno.YapCap`), `AppPaths` / `paths()` (state dir `yapcap`), per-provider `Managed*AccountConfig` structs, `migrate_provider_enablement`, and `write_changed_config_entries`. This directory holds its supporting modules.

- `panel_accounts.rs`: per-provider panel account-flag accessors (`panel_account_ids[_mut]`, `panel_account_ids_key`), `dedupe_account_ids`, and `migrate_panel_account_flags` (seeds panel lists from selected IDs only when the key is absent; preserves present-empty lists).
- `watch_update.rs`: `apply_watcher_update` applies only the changed keys reported by the COSMIC config watcher (empty key list replaces everything); unknown keys are ignored. Called from `src/app/provider_actions.rs`; the config subscription is in `src/app/mod.rs`.
- `command_code_tests.rs`: Command Code config round-trip tests.

## Adding or changing a config field (all of these)
1. Struct field in `Config`.
2. Value in `impl Default for Config`.
3. Name in the destructure at the top of `write_changed_config_entries`.
4. `set_changed!(field);` in the same function.
5. A match arm in `watch_update.rs` (`apply_general_watcher_key` for global settings, `apply_account_watcher_key` for per-provider account lists/managed accounts), keyed by the exact field name string.
6. For per-provider fields, also the provider arms in `provider_enablement` / `provider_enablement_key` / `provider_enablement_mut` / `selected_account_ids[_mut]` / `panel_account_ids[_mut]` / `panel_account_ids_key` as applicable.

Missing step 3 fails to compile; missing 4 or 5 compiles but silently drops persistence or live updates. `panel_accounts.rs` has a test that every provider's panel key is persisted and applied from watcher updates. Changing the persisted shape incompatibly requires bumping `#[version]` (settings dir `v600`).

## Tests
`cargo test config::`
