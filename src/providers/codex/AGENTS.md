# Codex Provider

ChatGPT/Codex usage via browser OAuth. Accounts are YapCap-owned only; `~/.codex/auth.json` is read solely to mark the system-active account, never imported.

## Files
- `mod.rs`: `fetch` (loads tokens, refreshes, calls usage endpoint, persists snapshot/metadata), `normalize_oauth` (response to `UsageSnapshot`), `system_active_account_id`.
- `account.rs`: discovery of managed accounts, identity matching/dedupe, `sync_managed_accounts`.
- `login.rs`: browser PKCE login with a local callback listener; `commit_login` decides create vs. update vs. targeted re-auth.
- `oauth.rs`: authorize URL, PKCE, code exchange, JWT claim extraction.
- `refresh.rs`: refresh-token grant.
- `opencode_import.rs`: explicit "restore from OpenCode" (provider key `openai`, OAuth entries only).
- `tests.rs`: fetch/refresh ordering and system-active tests. More tests are inline in `account.rs`, `login.rs`, `oauth.rs`, `opencode_import.rs`.

## Auth and storage
- OAuth client `app_EMoamEEZ73f0CkXaXp7hrann` against `https://auth.openai.com`; callback binds `127.0.0.1:1455`, falling back to `1457`.
- Credentials live in `<state>/yapcap/codex-accounts/<id>/{metadata,tokens}.json` via `ProviderAccountStorage` (0700 dir, 0600 files, no symlink following). `ManagedCodexAccountConfig.codex_home` is that directory; `sync_managed_accounts` rewrites it to the canonical path and strips a legacy `"system"` selection.
- Tokens refresh when within 5 min of expiry, and once more after a 401/403 from the usage endpoint. A missing refresh token is `RefreshUnavailable`. The refresh response may omit a new refresh token; the old one is kept.
- Identity match (`same_identity`): if both sides have a `provider_account_id` they must be equal; if neither has one, emails are compared case-insensitively; one-sided ids never match. Login/dedupe lookups need an email (login without one is rejected). Targeted re-auth must reject a different email or a different stored `provider_account_id`.
- Missing or malformed credentials are distinguished (`credential_status`): missing means `ActionRequired` with restore offered; malformed/symlinked means `AuthState::Error` with the storage error text.

## Usage
- `GET https://chatgpt.com/backend-api/wham/usage` with `Authorization: Bearer` and `ChatGPT-Account-Id`.
- `rate_limit.primary_window` / `secondary_window` become windows labelled by `limit_window_seconds` (18000 = "Session", 604800 = "Weekly", ±60 s), falling back to "Session"/"Weekly" by position. `credits.balance` becomes `provider_cost` in "credits". No windows and no balance is `NoUsageData`.
- Errors: `Unauthorized`, `RefreshUnavailable`, `RefreshHttp` 400/401/403 require user action; `RefreshHttp` 429/5xx and offline requests are transient. Codex has no `retry_after` handling.

## Coupling
- Account actions and the `credentials_available` handling live in `adapters/codex_adapter.rs`; `RestoreFromOpenCode` is offered only when credentials are missing without a storage error and `opencode_import_available()`.
- System-active detection (`system_active_account_id`) reads `~/.codex/auth.json` JWT claims (`id_token`, else `access_token`) and matches `provider_account_id`.
- OpenCode import re-reads the auth file at click time and rejects expired credentials; it validates against the usage endpoint before creating any storage. `YAPCAP_OPENCODE_AUTH_PATH` / `OPENCODE_AUTH_CONTENT` override the source (see `../AGENTS.md`).

## Tests
`cargo test providers::codex`.
