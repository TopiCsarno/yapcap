# Application

- `mod.rs` owns `AppModel`, messages, application wiring, and top-level state transitions.
- `applet/` renders the panel applet; `cells.rs` builds one panel cell per account flagged for panel display.
- `popup_view.rs` owns the popup shell and shared widgets.
- `provider_actions.rs` handles provider/account actions from the UI.
- `provider_assets.rs` loads provider artwork.
- `refresh.rs` builds per-account refresh tasks; `refresh/` holds eligibility rules, skip diagnostics, and tests.
- `refresh_scheduling.rs` owns provider refresh batches, shared refresh request evaluation, and stale-refresh recovery.
- `session.rs` dispatches account deletion, login, imports, reauthentication, and metadata synchronization.
- `state.rs` implements shared `AppState` accessors, selection lookup, and runtime updates.
- `tests.rs` and `tests/` contain app-level tests; `tests/panel_cells.rs` and `tests/refresh_batches.rs` cover panel cells and refresh batches.
- `window.rs` opens external URLs and schedules release checks with retry backoff.
- `host_auth_watch.rs` watches host authentication files and provider detection markers on Linux.
- `login/` contains login flow implementations and tests.
- `popup_view/` contains popup detail, badges, and settings views.
