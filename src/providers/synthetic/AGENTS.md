# Synthetic Provider

Synthetic subscription quotas via a user-supplied API key. Shared API-key login pattern: see `../AGENTS.md`.

## Files
- `mod.rs`: `fetch`, `status_error`, `parse` and per-quota window builders, `regeneration_tick_for`, `sync_managed_accounts`.
- `account.rs`: discovery and `apply_login_account`.
- `login.rs`: `KeyAuthenticationAdapter` impl.
- `opencode.rs`: prefill from OpenCode entry `synthetic` (type `api` only).
- `storage.rs`: `api_key.txt` read/write under the account dir.
- `tests.rs`: parsing, status mapping, tick, and sync tests.

## Auth and storage
- Key file `<state>/tanken/synthetic-accounts/<id>/api_key.txt` (0700/0600, symlinks rejected); metadata in COSMIC config.
- No environment-variable fallback and no host "Active" badge (`system_active_account_id` is always `None`). Missing or empty stored key is `LoginRequired`.

## Usage
- `GET https://api.synthetic.new/v2/quotas` (bearer). Windows in order: "5-hour" (from `rollingFiveHourLimit` remaining/max, else `subscription` requests/limit; 18000 s), "Weekly credits" (`weeklyTokenLimit.percentRemaining`; 604800 s; also fills a USD `provider_cost` from `maxCredits`/`remainingCredits` strings with non-numeric characters stripped), "Search (1h)", "Free tool calls (24h)". Zero or missing limits are skipped; no windows is `NoUsageData`. No identity or plan; source "API Key".
- `regeneration_tick_for` supplies the UI's gradual-regeneration step (5 h: 15 min / 5%; weekly: 202 min / 2%) and is used by `app/popup_view/detail.rs`; update both if window durations change.
- Status mapping: 401/403 `LoginRequired`; 5xx `UsageHttp`; there is no 429 handling or `retry_after` (a 429 surfaces as `UsageEndpoint`). Only `LoginRequired` requires user action.

## Tests
`cargo test providers::synthetic`.
