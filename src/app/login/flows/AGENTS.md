# Login Flows

One `LoginFlow` implementation per provider (trait and drivers in `../mod.rs`). Each file maps a provider's login state/events to `AppModel` fields and decides what a successful event writes to config. Network, token exchange, and account storage stay in `src/providers/`.

- `mod.rs`: module list and `pub(crate)` re-exports; add new flows here.
- Browser/device OAuth and imports (`antigravity`, `claude`, `codex`, `copilot`, `gemini`, `grok`): call `apply_login_success`. `codex` and `copilot` also serve OpenCode import via `login::start_with`; `grok` serves host-credential import.
- API-key flows (`kimi`, `minimax`, `opencode_go`, `vibe`, `zai`): `is_running` means the editing form is open; `prepare_for_reauth` pre-fills from the stored account. `zai` uses `apply_login_success_checked`; the others use `apply_login_success`.
- `command_code.rs`: browser sign-in, API-key entry, and explicit CLI import in one flow (uses `apply_login_success_checked`).

## Gotchas

- `account_exists` must check the provider's managed-account list in `Config`; `reauthenticate` relies on it to ignore stale rows.
- The API-key flows and `command_code` call `account_selection::select_account_after_login` inside the success closure so selection lands in the same `write_config` call as the new account; OAuth flows do not.
- Provider events that arrive after `cancel_login` hit cleared state; `on_event` must tolerate `None` state.

Tests: `../login_flow_tests/`.
