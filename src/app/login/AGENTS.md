# Login

Orchestrates provider sign-in from the UI: stores per-provider login state on `AppModel`, runs the flow's iced task, and on success writes the account to config and requests a refresh. Credential storage and protocol details live in `src/providers/`.

- `mod.rs`: the `LoginFlow` trait (state/handle accessors on `AppModel`, `prepare`, optional `prepare_for_reauth`, `wrap_event`, `on_event`) and the generic drivers `start_login`, `start_with` (caller-supplied prepare, used by imports), `reauthenticate`, `cancel_login`; `LoginEventKind` (one variant per provider, carried by `Message::LoginEvent`).
- `flows/`: one `LoginFlow` impl per provider.
- `legacy/`: per-provider `AppModel` methods that predate or sit outside the trait.
- `login_flow_tests/`: tests for the above.

## Invariants

- At most one running flow per provider: `start_login`/`start_with`/`reauthenticate` are no-ops while `is_running` is true; each clears the previous state first. `reauthenticate` also no-ops when `account_exists` is false.
- Handles are made abortable in `begin_login`; `cancel_login` aborts the handle and clears state. A failed `prepare` stores `failed_state(error)` instead of starting a task.
- Success must go through `apply_login_success` (logs, persists, then continues even if persisting failed) or `apply_login_success_checked` (returns `Err` without side effects if the config write fails; used by flows that must show the failure, currently Z.ai and Command Code). Both write config through `write_login_config` (which also runs `registry::sync_panel_ids_with_discoveries`), reconcile runtime, mark the account reauthenticated, resize the panel, and send an `AccountAction` refresh request carrying the account id.
- Config writes here use `AppModel::write_config`, never `Config` mutation plus a direct save.

## When you change X

- New provider flow: add `flows/<provider>.rs` and its re-exports in `flows/mod.rs` and `login/mod.rs`, a `LoginEventKind` variant, the `Message::LoginEvent` arm in `../mod.rs`, state + handle fields on `AppModel`, arms in `../session.rs`, and a `login_flow_tests/` file.
- Trait signature changes touch all 11 flows plus `login_flow_tests/support.rs`.

## Tests

`cargo test app::login`. Tests there that touch XDG state use `support::isolated_xdg` on top of `test_env()`.
