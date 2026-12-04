# Claude Account Tests

`tests.rs` covers the parent `../account.rs`: email-based dedupe, that `discover_accounts` never creates accounts, accounts with and without email, and `sync_managed_account_dirs` rewriting `config_dir` to the canonical state path. Run with `cargo test providers::claude::account`. Behaviour documentation lives in `../AGENTS.md`.
