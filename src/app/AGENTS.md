# App

The COSMIC application layer: `AppModel`, the `Message` enum and its handlers, panel rendering, refresh scheduling, login orchestration, and popup views. Provider network/storage logic lives in `src/providers/`, persisted state in `src/runtime.rs`, `src/shared_state.rs`, and `src/config.rs` (+ `src/config/`); this directory adapts them to UI state.

## File map

- `mod.rs`: `AppModel` fields, `Message`, `PopupRoute`, `init` (config migration, refresh-owner election), `view`/`subscription`, and the `handle_message_task` dispatch match.
- `provider_actions.rs`: handlers behind most messages: refresh-result merging (`handle_provider_refreshed`), shared-request writing/consuming, config/shared-runtime watcher updates, popup navigation, pagers, settings setters, panel-flag and account-selection toggles.
- `session.rs`: per-provider dispatch for account delete, start/cancel/reauthenticate login, OpenCode/Grok import, and post-refresh metadata sync. Exhaustive `match` on `ProviderId`.
- `config_write.rs`: `AppModel::write_config`, the only sanctioned way to mutate and persist `Config` from the UI.
- `state.rs`: `AppState` accessors and `begin/finish_provider_refresh` (the `is_refreshing` marker).
- `host_auth_watch.rs`: inotify subscription on host CLI auth files and detection markers; emits `Message::HostCliAuthChanged`.
- `codex_resets.rs`: Codex reset-credit dialog state machine (`PendingReset`, `ResetPhase`).
- `provider_assets.rs`: embedded provider SVGs (`color_icon` returns `None` for brands with no color art) and the app icon.
- `window.rs`: `xdg-open`, update-check task, exponential retry delay.
- `applet/`: panel rendering; see its `AGENTS.md`.
- `meter.rs` (+ `meter/tests.rs`): `UsageLevel` (normal <80% used, high >=80, critical >=95) and `meter_class`, which turns a level into a progress-bar style. The preferred accent/warning/destructive fill is replaced by the foreground colour when it has under 3:1 contrast against the surface or the theme is high-contrast; the outline picks the faintest alpha that stays at 3:1. `MeterSurface` is passed as a fn pointer: `MeterSurface::panel` for the applet, `popup_view::card_meter_surface` for cards. Nothing outside this file computes meter colours.
- `refresh.rs`, `refresh/`: per-account refresh task construction (`eligibility.rs` picks accounts and decides "due"; `diagnostics.rs` is skip-reason logging only).
- `refresh_scheduling.rs`, `refresh_scheduling/evaluation.rs`: owner-side batches and shared-request evaluation (`evaluation.rs` is log aggregation only).
- `login/`, `popup_view/`: see their `AGENTS.md`.

## Refresh model (spans `refresh*`, `provider_actions.rs`, `mod.rs`)

- Only the process holding `refresh_owner` fetches. Non-owners (extra panel instances, standalone popup) write a `ProviderRefreshRequest` to shared control via `write_provider_refresh_request`; the owner picks it up in `handle_shared_control_update` (generations `<=` the current one are ignored) and `schedule_shared_control_refreshes`.
- Request outcomes: `Scheduled`; `Consumed` (provider disabled, or nothing refreshable); `Pending` (`already_refreshing`, or `selection_pending` while an unselected provider awaits adoption). Only consumed/finished requests are removed. `User` and `AccountAction` reasons force past backoff; `ProviderSelected` does not.
- `schedule_provider_refresh` creates a `ProviderRefreshBatch` (provider, token, pending account ids, originating request) and calls `begin_provider_refresh`. One batch per provider. Tokens come from `next_refresh_batch_token` and never wrap to 0.
- `refresh_provider_task_for_process` treats `batch_token == 0` as an unscheduled call that must also pass the ready/not-refreshing checks; scheduled batches (non-zero) skip them because scheduling already checked.
- `handle_provider_refreshed` drops results whose provider/token/account is not in a live batch (stale or duplicate) and results for accounts no longer discovered. The batch finishes only when `pending_account_ids` empties; then it clears `is_refreshing`, runs `session::sync_metadata_after_refresh`, consumes the matching request, and re-evaluates remaining shared requests.
- `terminate_refresh_batch` is used for stale sweeps (`runtime::resolve_stale_refreshes`) and when a provider gets disabled; `restore_refresh_batch_markers` re-applies `is_refreshing` after an incoming shared-runtime snapshot would clear it.
- `eligible_refresh_account_ids` = selected ids then panel-flagged ids (deduped), or the single discovered account when nothing is configured (adoption). It drops undiscoverable accounts and `ActionRequired` accounts always, and backing-off accounts unless forced. `provider_refresh_due` compares `last_success_at` with `refresh_interval_seconds`.
- Reauthentication from another process rides on the request (`reauthenticated_account_ids`); the owner applies it in `apply_requested_reauthentications`.

## Conventions and coupling

- UI config changes go through `write_config`: it reloads the on-disk config under the cross-process lock, applies the closure to that fresh copy, and writes only changed entries. Demo mode (`demo_env::is_active`) keeps changes in memory. A new `Config` field also needs the watcher merge (`apply_watcher_update`) and `write_changed_config_entries` in `src/config/`.
- Anything that can change panel cells or their size must end with `sync_panel_suggested_bounds()`.
- New `Message` variant: add an arm in `handle_message_task` (`mod.rs`) and a handler in `provider_actions.rs` (or `session.rs`).
- New `AppModel` field: update all three constructors, `init` in `mod.rs`, `test_app` in `tests.rs`, and `test_app` in `login/login_flow_tests/support.rs`.
- New provider: besides the root checklist, add its `match` arms in `session.rs`, `provider_assets.rs`, `sync_metadata_after_refresh` (empty arm is fine), `login/` (flow + `LoginEventKind` variant + `AppModel` state/handle fields), `ProviderLoginStates` and `view_window` in `mod.rs`/`popup_view.rs`.

## Tests

- `tests.rs` holds shared `test_app(refresh_owner)` and general app tests; `tests/panel_cells.rs`, `tests/refresh_batches.rs`, `tests/value_display.rs` are submodules of it. `reauth_sync_tests.rs` covers cross-process reauthentication.
- `refresh/tests.rs`, `meter/tests.rs`, and tests inline in `session.rs`, `state.rs`, `codex_resets.rs`, `host_auth_watch.rs`, `provider_assets.rs`.
- Tests touching XDG/config use `crate::test_support::test_env()` (see root `AGENTS.md`); refresh tests that need real discovery use `test_env_without_demo()` in `refresh/tests.rs`.
- Focused runs: `cargo test app::tests::panel_cells`, `app::tests::refresh_batches`, `app::tests::value_display`, `app::refresh::tests`, `app::meter::tests`, `app::reauth_sync_tests`, `app::login`.
