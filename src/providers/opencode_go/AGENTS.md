# OpenCode Go Provider

OpenCode Go usage via a user-supplied API key. Shared API-key login pattern: `KeyAuthenticationAdapter` in `src/key_authentication.rs`.

## Files
- `mod.rs`: `fetch`/`fetch_at`, `environment_api_key`, `parse`, `sync_managed_accounts`.
- `account.rs`: discovery, `apply_login_account`, and `system_active_account_id` (match a key against stored `api_key.txt` files).
- `login.rs`: `KeyAuthenticationAdapter` impl.
- `opencode.rs`: prefill from OpenCode entry `opencode-go` (type `api` only).
- `storage.rs`: `api_key.txt` read/write under the account dir.

## Auth and storage
- Key file `<state>/yapcap/opencode-go-accounts/<id>/api_key.txt` (0700/0600, symlinks rejected); metadata in COSMIC config.
- Key resolution at fetch time: stored file, else env `OPENCODE_API_KEY`, then `OPENCODE_GO_API_KEY` (first non-empty). Nothing found is `LoginRequired`.
- Host "Active" badge (`adapters.rs::opencode_go_system_active_account_id`): the OpenCode `auth.json` key is compared with each stored key; otherwise the first non-empty env key is compared with stored keys, then falls back to an account whose `api_key_source` equals that env source (`env:OPENCODE_API_KEY` or `env:OPENCODE_GO_API_KEY`).

## Usage
- `GET https://opencode.ai/zen/go/v1/usage` (bearer). `usage.rolling` "5 Hour" (18000 s), `usage.weekly` "Weekly" (604800 s), `usage.monthly` "Monthly" (30 d); each needs `percent`, reset from RFC 3339 `resetsAt`. No windows is `NoUsageData`. No identity or plan; source "API Key".
- Status mapping: 401 `LoginRequired`; 403 `EntitlementRequired` (no re-auth prompt, not transient; the key is valid but lacks a Go subscription); 429 `RateLimited` (integer `Retry-After`); 5xx `UsageHttp`. Only `LoginRequired` requires user action.

## Tests
Inline in each file (HTTP status mapping tests use a one-shot TCP server). `cargo test providers::opencode_go`.
