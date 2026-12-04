# OpenRouter Provider

OpenRouter credit balance via a user-supplied API key. Shared API-key login pattern: see `../AGENTS.md`.

## Files
- `mod.rs`: `fetch` (credits endpoint, then per-key fallback), `parse` (credits), `parse_key`, `sync_managed_accounts`.
- `account.rs`: discovery and `apply_login_account`.
- `login.rs`: `KeyAuthenticationAdapter` impl.
- `opencode.rs`: prefill from OpenCode entry `openrouter` (type `api` only).
- `storage.rs`: `api_key.txt` read/write under the account dir.
- `tests.rs`: parsing and `sync_managed_accounts` tests.

## Auth and storage
- Key file `<state>/tanken/openrouter-accounts/<id>/api_key.txt` (0700/0600, symlinks rejected); metadata in COSMIC config.
- Key resolution at fetch time: stored file, else `OPENROUTER_API_KEY`; empty or absent is `LoginRequired`. The `env:OPENROUTER_API_KEY` source only matters for system-active matching in `adapters.rs`.

## Usage
- Primary `GET https://openrouter.ai/api/v1/credits`: `total_usage / total_credits` becomes a single "Credits" window (no reset) plus a USD `provider_cost` (limit = `total_credits`); `total_credits <= 0` gives 0% and no cost. Any failure of this request (including 401/429/5xx, which are not mapped) falls through silently to the fallback.
- Fallback `GET https://openrouter.ai/api/v1/key`: `usage / limit` (limit must be > 0, else `NoUsageData`). Only this request's status is mapped: 401/403 `LoginRequired`; 429 `RateLimited` (integer `Retry-After`); 5xx `UsageHttp`. A body `error` is `ApiError`. Source "API Key"; only `LoginRequired` requires user action.

## Tests
`cargo test providers::openrouter`.
