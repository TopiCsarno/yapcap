# Login Flow Tests

Unit tests that drive the `LoginFlow` drivers against a real `AppModel` (no UI) and assert state transitions, config writes, and refresh requests.

- `support.rs`: `test_app()` (a hand-built `AppModel`; must be updated whenever `AppModel` gains a field), `isolated_xdg` (scratch XDG dirs on top of `test_env()`), and account fixture builders.
- `generic.rs`: shared driver behaviour (already-running no-op, cancel clears state, reauth of an unknown account is a no-op) over a subset of flows.
- `key_authentication.rs` + `key_authentication_cases.rs`: the same scenarios run for each API-key provider through the `KeyAuthenticationCase` trait; a new API-key provider adds a case there rather than a copy of the tests.
- Provider files (`antigravity`, `claude`, `codex`, `command_code`, `copilot`, `gemini`, `grok`, `kimi`, `minimax`, `opencode_go`, `openrouter`, `zai`): provider-specific flows, imports, and reauth. `mod.rs` registers them; `synthetic` is covered only via the key-authentication cases.

Run: `cargo test app::login::login_flow_tests` (or `...::key_authentication`).
