# Kimi Provider

Kimi Coding usage via a user-supplied API key. Login/storage mechanics are the shared API-key pattern described in `../AGENTS.md`.

## Files
- `mod.rs`: `fetch` (key resolution, usage request, status mapping), `parse`, `sync_managed_accounts` (drops config entries with an empty `api_key_source`).
- `account.rs`: discovery from config entries whose storage dir validates; `apply_login_account` replaces by id.
- `login.rs`: `KeyAuthenticationAdapter` impl (see `src/key_authentication.rs`); label required and unique, key must be unique across accounts.
- `moonshot.rs`: fetches and parses the Moonshot Platform credit balance.
- `opencode.rs`: prefill from OpenCode entry `kimi-for-coding` (type `api` only).
- `storage.rs`: `api_key.txt` read/write under the account dir.
- `tests.rs`: Kimi usage parsing and Moonshot fallback selection tests.

## Auth and storage
- Key file: `<state>/yapcap/kimi-accounts/<id>/api_key.txt` written via `ProviderAccountStorage::write_text_file` (0700 dir, 0600 file, symlinks rejected). Account metadata (label, `api_key_source`, timestamps) lives in COSMIC config; YapCap writes `api_key_source = "stored"`.
- Key resolution at fetch time: stored file first, then `KIMI_API_KEY` from the environment, regardless of `api_key_source`. An `env:KIMI_API_KEY` source is only used for system-active matching in `adapters.rs`. Nothing is found means `LoginRequired`.

## Usage
- `GET https://api.kimi.com/coding/v1/usages` (bearer). `usage` becomes a "Weekly" window (604800 s) from limit/used/remaining strings; each `limits[]` entry with `window.duration` (minutes) becomes "Rate Limit (<n>m)". A response `error` is `ApiError`; no windows is `NoUsageData`. Plan is `user.membership.level`; source "API Key".
- With a resolved API key, `LoginRequired` or `NoUsageData` from Kimi Coding triggers `GET https://api.moonshot.ai/v1/users/me/balance` with the same key. If Moonshot fails, its `RateLimited`, `UsageHttp`, or `UsageEndpoint` with an HTTP status takes precedence. Otherwise, return the original Kimi error.
- Status mapping: 401/403 `LoginRequired`; 429 `RateLimited` (integer `Retry-After`); 5xx `UsageHttp`; others `UsageEndpoint`. Only `LoginRequired` requires user action; `RateLimited`, 5xx and offline are transient.

## Tests
Usage parsing and fallback selection tests are in `tests.rs`. Moonshot balance parser tests are inline in `moonshot.rs`. Run `cargo test providers::kimi`.
