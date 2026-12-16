# Rust Source

Crate `yapcap` (binary `yapcap`). `main.rs` declares every top-level module and starts the COSMIC applet (panel mode when a `COSMIC_PANEL_*` env var is present, standalone window otherwise). Repo-wide rules and the architecture overview are in the root AGENTS.md; this file is the module map.

## Startup order (`main.rs`)
- `i18n::init` with the desktop's requested languages, then `logging::init` (default filter `yapcap=debug` in debug builds, `yapcap=info` in release; stderr gets warnings only when it is not a terminal), then `cosmic::applet::run` / `cosmic::app::run`.

## Module map
- `account_selection.rs`: selects the newly logged-in account in `Config` after login.
- `auth.rs`: shared auth-token claim parsing (JWT claims).
- `config.rs` + `config/`: COSMIC config struct, paths, persistence; see `config/AGENTS.md`.
- `currency_format.rs`: credit/currency value formatting.
- `debug_env.rs`: debug builds only (`#[cfg(debug_assertions)]`); `YAPCAP_DEBUG=no_codex,no_claude,no_cursor` simulates login-required providers.
- `demo_env.rs` + `demo_env/`: demo mode, active only in debug builds (`YAPCAP_DEMO` truthy; `is_active()` is always false in release). It runs under the normal `APP_ID`, so it shares the real config and shared state keys. `apply_config` and `apply` inject fake accounts/snapshots with `yapcap-demo:` IDs into the in-memory config and state; provider detection, host-auth watching, refresh tasks, runtime persistence, and `write_config` disk writes (memory only) are skipped while active. `strip_leaked_state` removes demo IDs that leaked into a real config. `demo_env/command_code.rs` holds the Command Code demo account.
- `detection.rs`: detects locally available provider credential sources.
- `error.rs`: error types and user-facing error conversion.
- `i18n.rs`: embeds `i18n/` (`rust-embed`) and provides the `fl!` macro.
- `key_authentication.rs`: shared API-key account behaviour.
- `logging.rs`: log filter levels, stderr and daily file logging setup; prunes old dated logs.
- `model.rs`: shared types (`ProviderId`, `AppState`, `UsageSnapshot`, runtime states).
- `provider_enablement.rs`: resolves whether a provider is enabled (Auto/Enabled/Disabled).
- `refresh_owner.rs`: cross-process file lock (`refresh-owner.lock` in the state dir) so only one process refreshes.
- `runtime.rs`: loads, refreshes and persists runtime state; `YAPCAP_DEBUG_OFFLINE` (debug builds) routes HTTP through a dead proxy.
- `shared_state.rs`: versioned shared runtime/control state exchanged between processes via COSMIC config.
- `test_support.rs`: `#[cfg(test)]` only; `test_env()` isolates XDG dirs (see root AGENTS.md).
- `updates.rs`: GitHub release check.
- `usage_display.rs`: usage-value and reset-window formatting.
- `account_storage/`, `app/`, `config/`, `providers/`: each has its own AGENTS.md.

## Tests
- Unit tests live beside code; focused runs: `cargo test demo_env`, `cargo test usage_display`, `cargo test refresh_owner`.
