# Z.AI Coding Plan Provider

Z.AI coding-plan quota via a user-supplied API key. Shared API-key login pattern: `KeyAuthenticationAdapter` in `src/key_authentication.rs`.

## Files
- `mod.rs`: `fetch`/`fetch_with_endpoint` and status classification; `sync_managed_accounts`.
- `quota.rs`: `parse` of the quota envelope into fixed-order windows.
- `account.rs`: discovery and `apply_login_account`.
- `login.rs`: `KeyAuthenticationAdapter` impl with local label/key validation.
- `opencode.rs`: OpenCode entries `zai-coding-plan` then `zai` (type `api`); `has_usable_api_key_at` also feeds content-aware provider detection in `src/detection.rs`.
- `storage.rs`: `api_key.txt` read/write/delete; `normalize_api_key` trims and rejects empty/control-character keys.

## Auth and storage
- Key file `<state>/yapcap/zai-accounts/<id>/api_key.txt` (0700/0600, symlinks rejected); metadata in COSMIC config. `sync_managed_accounts` keeps only `api_key_source` `stored` or `demo`.
- No environment-variable fallback and no host "Active" badge (`system_active_account_id` is `None`; adapter test pins this).
- `fetch_with_endpoint` ignores the passed client and builds `runtime::http_client_without_redirects()` so the key cannot follow a redirect to another host. It sends `Authorization: Bearer <key>` first and retries once with the raw key only if that returns 401. Keep both properties when refactoring.
- A stored key that fails normalization is `InvalidApiKey`; an empty/unreadable one is `LoginRequired`.

## Usage
- `GET https://api.z.ai/api/monitor/usage/quota/limit`. The envelope must have `code == 200` and `success == true` (else `InvalidEnvelope`).
- Limits are classified by `(type, unit, number)`: `CREDIT_LIMIT`/`TOKENS_LIMIT` with (3,5) is "5 Hour" (18000 s), with (6,1) is "Weekly" (604800 s); `TIME_LIMIT` (5,1) is "MCP" (window measured from `startTime`/`endTime`). Other limits are ignored; first match per slot wins; output order is 5 Hour, Weekly, MCP. Used% is `percentage`, else `currentValue/usage` or `(usage-remaining)/usage`. Reset from `nextResetTime` (ms). Plan is `data.level` (Lite/Pro/Max normalized). No windows is `NoUsageData`.
- Status mapping: 401/403 `LoginRequired`; 429 `RateLimited` (integer `Retry-After`); any other non-success `UsageHttp`. `LoginRequired` and `InvalidApiKey` require user action.

## Tests
Inline in `mod.rs`, `quota.rs`, `storage.rs`, `opencode.rs`, `account.rs`; fixtures `fixtures/zai/` (schema notes in its README). Run `cargo test providers::zai`.
