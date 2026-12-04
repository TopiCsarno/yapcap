# Grok Provider

xAI Grok (grok-cli) credit usage via xAI OAuth. Accounts are Tanken-owned; the host CLI's `~/.grok/auth.json` is read for the system-active match and for an explicit "restore from Grok CLI" import.

## Files
- `mod.rs`: `fetch`/`fetch_at` (preflight refresh, billing request, one refresh+retry on 401) and re-exports. Several items carry `#[allow(dead_code)]`, which repo rules discourage; do not add more.
- `oauth.rs`: PKCE, authorize URL, code exchange, refresh, JWT claim decoding (`email`, `name`, `sub`, `team_id`, `tier`).
- `login.rs`: loopback browser login (`prepare`, `prepare_targeted`) and host-CLI import (`prepare_host_import`); both end in `commit_and_fetch`, which stores the account then fetches a snapshot to validate it.
- `account.rs`: host credential reader, `system_active_account_id`, discovery, dedupe, dir resync, `apply_login_account`.
- `usage.rs`: billing JSON to `UsageSnapshot`.
- `tests.rs`: all Grok tests (billing parsing, OAuth endpoints, host credentials, fetch/refresh, login flows) with mock servers; the loopback OAuth tests inject a fake browser launcher.

## Auth and storage
- Issuer `https://auth.x.ai`, client `b1a00492-073a-47ea-816f-4c329264a828`, scopes `openid profile email offline_access grok-cli:access api:access`; redirect `http://127.0.0.1:<ephemeral port>/callback` (state-checked).
- Storage: `<state>/tanken/grok-accounts/<id>/{metadata,tokens,snapshot}.json` via `ProviderAccountStorage`; `tokens.token_id` holds the id_token when the refresh response returns one; a refresh response without a scope keeps the old scope.
- Host file `~/.grok/auth.json` (host user home): entry `https://auth.x.ai::<client id>` (falls back to any key starting `https://auth.x.ai::`); access token from `key` or `access_token`; `expires_at` may be unix seconds, numeric string, or RFC 3339; missing expiry defaults to +1 h on import. Read-only; never written.
- System-active match: host `user_id` equals a managed `provider_account_id`, else email match unless both sides have differing user ids.
- Import/re-auth identity must agree with the target account; mismatches are rejected before storage is touched. A missing refresh token is stored as empty and later yields `RefreshUnavailable`.
- Refresh when within 5 min of expiry (empty refresh token is `RefreshUnavailable`), plus one retry after a 401; a second 401 is `Unauthorized`.

## Usage
- `GET https://cli-chat-proxy.grok.com/v1/billing?format=credits` with bearer token.
- One "Weekly" window (604800 s): used% from `config.creditUsagePercent`, else the `GrokBuild` entry of `productUsage`, else 0; reset from `currentPeriod.end` (invalid RFC 3339 is `InvalidResetTimestamp`). `prepaidBalance.val > 0` becomes `provider_cost` ("credits"); a positive `onDemandCap` becomes `ExtraUsageState::Active`. Plan is `subscriptionTier`. Missing `config` is `NoUsageData`.
- Errors: `CredentialsMissing`, `Unauthorized`, `RefreshUnavailable`, and `TokenRefreshHttp` 4xx except 429 require user action; 429 is `RateLimited` (integer `Retry-After`); 429/5xx on usage or refresh and offline are transient.

## Coupling
`adapters/grok_adapter.rs` offers `RestoreFromGrok` only when `~/.grok/auth.json` has usable credentials.

## Tests
`cargo test providers::grok` (tests live in `tests.rs`, ~1800 lines; split by area if extending).
