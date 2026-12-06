# OpenRouter Provider

- `mod.rs` fetches and normalizes OpenRouter credit balance from `/api/v1/credits`, falling back to per-key usage from `/api/v1/key`.
- `account.rs` manages labeled API-key accounts.
- `login.rs` implements API-key login and reauthentication.
- `opencode.rs` supports optional one-time OpenCode key prefill.
- `storage.rs` reads and writes private API-key files; account metadata lives in COSMIC configuration.
- `tests.rs` covers response parsing and managed-account syncing.
