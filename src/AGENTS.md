# Rust Source

Crate `tanken` (binary `tanken`). `main.rs` declares every top-level module and starts the COSMIC applet (panel mode when a `COSMIC_PANEL_*` env var is present, standalone window otherwise). Repo-wide rules and the architecture overview are in the root AGENTS.md; this file is the module map.

## Startup order (`main.rs`)
- `legacy_migration::migrate_legacy_data()` runs first, before i18n and logging, because logging creates `~/.local/state/tanken/logs`, and a target that already holds data is never migrated into. It copies (never moves) the YapCap data. Its result is only logged after `logging::init` succeeds. Keep that order.
- Then `i18n::init`, then `logging::init`, then `cosmic::applet::run` / `cosmic::app::run`.

## Module map
- `account_selection.rs`: selects the newly logged-in account in `Config` after login.
- `auth.rs`: shared auth-token claim parsing (JWT claims).
- `config.rs` + `config/`: COSMIC config struct, paths, persistence; see `config/AGENTS.md`.
- `currency_format.rs`: credit/currency value formatting.
- `debug_env.rs`: debug builds only (`#[cfg(debug_assertions)]`); `TANKEN_DEBUG=no_codex,no_claude,no_cursor` simulates login-required providers.
- `demo_env.rs` + `demo_env/`: debug-build-only demo mode (`TANKEN_DEMO` truthy; `is_active()` is always false in release). The process uses `config::DEMO_APP_ID` (`io.github.Ashex.Tanken.Demo`) through `config::app_id()` and its own `refresh-owner-demo.lock`, so it is isolated from the real applet's config, shared state, and refresh ownership. `apply_config` and `apply` inject fake accounts/snapshots with `tanken-demo:` IDs into the in-memory config and state; detection, host-auth watching, `write_config` disk writes, and runtime persistence are skipped while active. `strip_leaked_state` removes demo IDs that leaked into a real config. `demo_env/command_code.rs` holds the Command Code demo account; add a per-provider demo file there when a provider needs demo data. Used for screenshots.
- `detection.rs`: detects locally available provider credential sources.
- `error.rs`: error types and user-facing error conversion.
- `i18n.rs`: embeds `i18n/` and provides the `fl!` macro.
- `key_authentication.rs`: shared API-key account behaviour.
- `legacy_migration.rs` + `legacy_migration/tests.rs`: one-time copy of the old YapCap state dir (`yapcap`->`tanken`) and COSMIC config (`io.github.TopiCsarno.YapCap`->current app ID), rewriting absolute state paths inside the staged config. Skips `logs`, lock files; no-op under Flatpak (`FLATPAK_ID`); guarded by a file lock and a staging directory so it runs once.
- `logging.rs`: file logging setup.
- `model.rs`: shared types (`ProviderId`, `AppState`, `UsageSnapshot`, runtime states).
- `provider_enablement.rs`: resolves whether a provider is enabled (Auto/Enabled/Disabled).
- `refresh_owner.rs`: cross-process lock and ownership so only one process refreshes; also file-lock helpers.
- `runtime.rs`: loads, refreshes and persists runtime state; has debug offline switches.
- `shared_state.rs`: versioned shared runtime/control state exchanged between processes via COSMIC config.
- `test_support.rs`: `#[cfg(test)]` only; `test_env()` isolates XDG dirs (see root AGENTS.md).
- `updates.rs`: GitHub release check.
- `usage_display.rs`: usage-value and reset-window formatting.
- `account_storage/`, `app/`, `config/`, `providers/`: each has its own AGENTS.md.

## Tests
- Unit tests live beside code; focused runs: `cargo test legacy_migration`, `cargo test demo_env`, `cargo test usage_display`.
