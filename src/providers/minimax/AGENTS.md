# Minimax Provider

Minimax.io token-plan usage via a user-supplied API key. Login/storage mechanics are the shared API-key pattern implemented by `KeyAuthenticationAdapter` in `src/key_authentication.rs`.

## Files
- `mod.rs`: `fetch`, status mapping, `parse`, `sync_managed_accounts`.
- `account.rs`: discovery from config entries whose storage dir validates.
- `login.rs`: `KeyAuthenticationAdapter` impl; label required and unique per provider.
- `opencode.rs`: prefill from OpenCode entry `minimax` (type `api` only).
- `storage.rs`: `api_key.txt` read/write under the account dir.

## Auth and storage
- Key file `<state>/yapcap/minimax-accounts/<id>/api_key.txt` (0700/0600, symlinks rejected). Metadata in COSMIC config with `api_key_source = "stored"`.
- Key resolution at fetch time: stored file, else `MINIMAX_API_KEY`; empty or absent is `LoginRequired`. `env:MINIMAX_API_KEY` sources only matter for system-active matching in `adapters.rs`.

## Usage
- `GET https://www.minimax.io/v1/token_plan/remains` (bearer). Non-zero `base_resp.status_code` is `ApiError`; empty/missing `model_remains` or no windows is `ParseTokenPlan`.
- Per model, up to two windows: "<model> (5h)" from `current_interval_*` and "<model> (Weekly)" from `current_weekly_*`. Used% is `100 - remaining_percent`. Labels embed counts (`total - usage_count` over `total`) when totals are present, else a percent. Reset uses `end_time` (ms) if in the future, else `remains_time`; window length is `end - start`, falling back to 5 h / 7 d. Plan "Minimax.io", source "API Key".
- Status mapping: 401/403 `LoginRequired`; 429 `RateLimited` (integer `Retry-After`); 5xx `UsageHttp`. Only `LoginRequired` requires user action.

## Tests
Inline in each file; `cargo test providers::minimax`.
