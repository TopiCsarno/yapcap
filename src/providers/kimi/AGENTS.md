# Kimi Provider

- `mod.rs` exposes Kimi provider operations.
- `account.rs` manages labeled API-key accounts.
- `login.rs` implements API-key login and reauthentication.
- `moonshot.rs` fetches the Moonshot Platform balance used as a fallback when the Kimi Coding endpoint has no usage data.
- `opencode.rs` supports optional one-time OpenCode key prefill.
- `storage.rs` reads and writes private API-key files; account metadata lives in COSMIC configuration.
