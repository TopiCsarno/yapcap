# App

The COSMIC application layer: `AppModel`, the `Message` enum and its handlers, panel rendering, refresh scheduling, login orchestration, and popup views. Provider network/storage logic lives in `src/providers/`, persisted state in `src/runtime.rs`, `src/shared_state.rs`, and `src/config.rs` (+ `src/config/`); this directory adapts them to UI state.

## File map

- `mod.rs`: `AppModel` fields, `Message`, `PopupRoute`, `LaunchMode`, `init` (config migration, refresh-owner election, startup refresh), `view`/`view_window`/`subscription`, and the `handle_message_task` dispatch match.
- `provider_actions.rs`: handlers behind most messages: refresh-result merging (`handle_provider_refreshed`), shared-request writing/consuming, config/shared-runtime watcher updates, host CLI auth changes, popup navigation, pagers, settings setters, panel-flag and account-selection toggles, and `AppModel::write_config`.
- `session.rs`: per-provider dispatch for account delete, start/cancel/reauthenticate login, OpenCode/Grok import, and post-refresh metadata sync. Exhaustive `match` on `ProviderId`.
- `state.rs`: `AppState` accessors and `begin/finish_provider_refresh` (the `is_refreshing` marker).
- `host_auth_watch.rs`: `notify` watcher on host CLI auth files and detection markers; emits `Message::HostCliAuthChanged` (debounced, off in demo mode).
- `provider_assets.rs`: embedded provider SVGs (`Default`/`Reversed` variants; `provider_icon_variant` picks by dark theme) and the app icon.
- `window.rs`: `xdg-open`, update-check task, exponential retry delay.
- `applet/`: panel rendering; see its `AGENTS.md`.
- `refresh.rs`, `refresh/`: per-account refresh task construction and Cursor status refresh (`eligibility.rs` picks accounts and decides "due"; `diagnostics.rs` is skip-reason logging only).
- `refresh_scheduling.rs`, `refresh_scheduling/evaluation.rs`: owner-side batches and shared-request evaluation (`evaluation.rs` is log aggregation only).
- `login/`, `popup_view.rs` + `popup_view/`: see their `AGENTS.md` (`popup_view.rs` is the popup shell).

## Refresh model (spans `refresh*`, `provider_actions.rs`, `mod.rs`)

- Only the process holding `refresh_owner` fetches. Every process, owner or not, writes a `ProviderRefreshRequest` to shared control via `write_provider_refresh_request` and then runs `handle_shared_control_update` locally; only the owner schedules (generations `<=` the current one are ignored). The owner also picks requests up from the shared-control watcher and `schedule_shared_control_refreshes`. Taking ownership (at startup or after waiting) clears stale requests.
- Request outcomes: `Scheduled`; `Consumed` (provider disabled, or nothing refreshable); `Pending` (`already_refreshing`, or `selection_pending` while an unselected provider awaits adoption). Only consumed/finished requests are removed. `User` and `AccountAction` reasons force past backoff; `ProviderSelected` does not.
- `schedule_provider_refresh` creates a `ProviderRefreshBatch` (provider, token, pending account ids, originating request) and calls `begin_provider_refresh`. One batch per provider. Tokens come from `next_refresh_batch_token` and never wrap to 0.
- With no selected account, `refreshable_account_ids` adopts the first eligible account into config via `write_config` before dispatching.
- `refresh_provider_task_for_process` returns no task in demo mode and treats `batch_token == 0` as an unscheduled call that must also pass the ready/not-refreshing checks; scheduled batches (non-zero) skip them because scheduling already checked.
- `handle_provider_refreshed` drops results whose provider/token/account is not in a live batch (stale or duplicate) and results for accounts no longer discovered. Provider-level `account_status`/`error` are only taken from results for accounts that were selected. The batch finishes only when `pending_account_ids` empties; then it clears `is_refreshing`, runs `session::sync_metadata_after_refresh`, consumes the matching request, and re-evaluates remaining shared requests. A finished Cursor batch also triggers a Cursor account-status refresh.
- `terminate_refresh_batch` is used for stale sweeps (`runtime::resolve_stale_refreshes`) and when a provider gets disabled (config watcher); `restore_refresh_batch_markers` re-applies `is_refreshing` after an incoming shared-runtime snapshot would clear it.
- `eligible_refresh_account_ids` = selected ids then panel-flagged ids (deduped), or the single discovered account when nothing is configured (adoption). It drops undiscoverable accounts and `ActionRequired` accounts always, and backing-off accounts unless forced. `provider_refresh_due` compares `last_success_at` with `refresh_interval_seconds`; `Tick` polls every 10 s.
- Reauthentication from another process rides on the request (`reauthenticated_account_ids`); the owner applies it in `apply_requested_reauthentications`.

## Conventions and coupling

- UI config changes go through `AppModel::write_config` (`provider_actions.rs`): it applies the closure to a clone of the in-memory config, returns early if nothing changed, and writes only the changed entries (`config::write_changed_config_entries`) before adopting the clone; a failed write leaves the in-memory config untouched and returns `false`. Demo mode (`demo_env::is_active`) keeps changes in memory only. It does not reload from disk first. A new `Config` field also needs the watcher merge (`apply_watcher_update` in `src/config/watch_update.rs`) and `write_changed_config_entries` in `src/config.rs`.
- Anything that can change panel cells or their size must end with `sync_panel_suggested_bounds()`.
- New `Message` variant: add an arm in `handle_message_task` (`mod.rs`) and a handler in `provider_actions.rs` (or `session.rs`).
- New `AppModel` field: update `init` in `mod.rs`, `test_app` in `tests.rs`, and `test_app` in `login/login_flow_tests/support.rs` (`session.rs` tests reuse `tests::test_app`).
- New provider: besides the root checklist, add its `match` arms in `session.rs`, `provider_assets.rs`, `sync_metadata_after_refresh` (empty arm is fine), `login/` (flow + `LoginEventKind` variant + `AppModel` state/handle fields), `ProviderLoginStates` and `view_window` in `mod.rs`/`popup_view.rs`.

## Tests

- `tests.rs` holds shared `test_app(refresh_owner)` and general app tests; `tests/panel_cells.rs` and `tests/refresh_batches.rs` are submodules of it. `reauth_sync_tests.rs` covers cross-process reauthentication.
- `refresh/tests.rs` and tests inline in `session.rs`, `state.rs`, `host_auth_watch.rs`, `popup_view.rs`, `popup_view/detail.rs`.
- Tests touching XDG/config use `crate::test_support::test_env()` (see root `AGENTS.md`); refresh tests that need real discovery use `test_env_without_demo()` in `refresh/tests.rs` (removes `YAPCAP_DEMO`).
- Focused runs: `cargo test app::tests::panel_cells`, `app::tests::refresh_batches`, `app::refresh::tests`, `app::reauth_sync_tests`, `app::session::tests`, `app::login`.
