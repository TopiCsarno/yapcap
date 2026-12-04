# Codex Provider

ChatGPT/Codex usage via browser OAuth. Accounts are Tanken-owned only; `~/.codex/auth.json` is read solely to mark the system-active account, never imported.

## Files
- `mod.rs`: `fetch` (loads tokens, refreshes, calls usage endpoint, persists snapshot/metadata) and `normalize_oauth` (response to `UsageSnapshot`).
- `account.rs`: discovery of managed accounts, identity matching/dedupe, `sync_managed_accounts`.
- `login.rs`: browser PKCE login with a local callback listener; `commit_login` decides create vs. update vs. targeted re-auth.
- `oauth.rs`: authorize URL, PKCE, code exchange, JWT claim extraction.
- `refresh.rs`: refresh-token grant.
- `opencode_import.rs`: explicit "restore from OpenCode" (provider key `openai`, OAuth entries only).
- `reset_credits.rs`, `reset_credits/`: banked rate-limit reset credits. `availability.rs` parses the list and diffs against seen fingerprints; `redemption.rs` is the two-step `prepare` (GET) then `consume` (POST with idempotency key) used by `app/codex_resets.rs`.
- `tests.rs`, `reset_credits/tests.rs`: unit tests. More tests are inline in `account.rs`, `login.rs`, `opencode_import.rs`, `reset_credits/redemption.rs`.

## Auth and storage
- OAuth client `app_EMoamEEZ73f0CkXaXp7hrann` against `https://auth.openai.com`; callback binds `127.0.0.1:1455`, falling back to `1457`.
- Credentials live in `<state>/tanken/codex-accounts/<id>/{metadata,tokens}.json` via `ProviderAccountStorage` (0700 dir, 0600 files, no symlink following). `ManagedCodexAccountConfig.codex_home` is that directory; `sync_managed_accounts` rewrites it to the canonical path and strips a legacy `"system"` selection.
- Tokens refresh when within 5 min of expiry, and once more after a 401/403 from the usage endpoint. A missing refresh token is `RefreshUnavailable`. The refresh response may omit a new refresh token; the old one is kept.
- Identity match: same `provider_account_id` AND agreeing email (shared workspace ids with different emails stay separate). Re-login of an account with no captured email matches by email. Targeted re-auth must reject a different identity.
- Missing or malformed credentials are distinguished (`credential_status`): missing means `ActionRequired` with restore offered; malformed/symlinked means `AuthState::Error` with the storage error text.

## Usage
- `GET https://chatgpt.com/backend-api/wham/usage` with `Authorization: Bearer` and `ChatGPT-Account-Id`.
- `rate_limit.primary_window` / `secondary_window` become windows labelled by `limit_window_seconds` (18000 = "Session", 604800 = "Weekly", ±60 s), falling back to "Session"/"Weekly" by position. `credits.balance` becomes `provider_cost` in "credits". No windows and no balance is `NoUsageData`.
- Errors: `Unauthorized`, `RefreshUnavailable`, `RefreshHttp` 400/401/403 require user action; `RefreshHttp` 429/5xx and offline requests are transient. Codex has no `retry_after` handling.
- `fetch` spawns a best-effort `reset_credits::check_and_notify` (5 s timeout, no redirects) after success. The first observation per account is a silent baseline stored in `reset-notifications.json` in the account dir; later new credits fire a `notify-send` alert. The state file is only written after the notification succeeds.

## Coupling
- Account actions and the `credentials_available` handling live in `adapters/codex_adapter.rs`; `RestoreFromOpenCode` is offered only when credentials are missing without a storage error and `opencode_import_available()`.
- System-active detection (`system_active_account_id`) reads `~/.codex/auth.json` JWT claims and matches `provider_account_id`.
- OpenCode import re-reads the auth file at click time and rejects expired credentials; it creates no storage if validation fails. `TANKEN_OPENCODE_AUTH_PATH` / `OPENCODE_AUTH_CONTENT` override the source (see `../AGENTS.md`).

## Tests
`cargo test providers::codex`; reset credits alone: `cargo test providers::codex::reset_credits`.
