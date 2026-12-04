# Antigravity Provider

- `mod.rs` exposes the provider implementation.
- `account.rs` defines managed account identity and storage behavior.
- `login.rs` implements Google OAuth login.
- `plan_label.rs` formats plan labels.
- `tier.rs` resolves the effective tier id (paid tier over current tier).
- `tests.rs` holds the provider fetch and endpoint tests.
- `quota.rs` parses and groups model quota windows.
