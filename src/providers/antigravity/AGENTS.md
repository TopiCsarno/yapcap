# Antigravity Provider

Google Antigravity quota via Google OAuth against the Antigravity Code Assist host. Accounts are YapCap-owned only; nothing is read from a host install.

## Files
- `mod.rs`: endpoints/env overrides, `fetch`/`fetch_at` (preflight refresh, `loadCodeAssist`, quota summary, one reactive refresh on 401), headline selection, error mapping from `GeminiError`/`GoogleRefreshError`.
- `tier.rs`: `effective_tier_id` (prefers `paidTier` unless it is `FREE_TIER`, else `currentTier`).
- `tests.rs`: fetch/refresh/endpoint tests against mock servers.
- `quota.rs`: `retrieveUserQuotaSummary` request and `normalize_quota_summary` (groups of buckets to windows, stripping a trailing `" Remaining"` from labels).
- `plan_label.rs`: tier id to Free/Pro/Ultra/"Plan".
- `account.rs`: normalized-email identity, dedupe, dir resync, private-dir creation, `apply_login_account`.
- `login.rs`: browser PKCE login on an ephemeral `127.0.0.1` port (redirect `http://localhost:<port>/oauth/callback`); reuses `gemini::id_token` and `gemini::code_assist`.

## Auth and storage
- Storage: `<state>/yapcap/antigravity-accounts/<id>/{metadata,tokens,snapshot}.json`; metadata keeps `antigravity_last_tier_id`. Account ids are `antigravity-<millis>-<pid>`.
- Refresh via `google_oauth` (within 5 min of expiry, plus at most one reactive refresh per fetch after a 401). Re-auth must return the same email (case-insensitive); other logins match an existing account by normalized email and replace it.
- Overrides (empty/whitespace values are ignored): `YAPCAP_ANTIGRAVITY_HOST` (default `cloudcode-pa.googleapis.com`), `YAPCAP_ANTIGRAVITY_CLIENT_ID`, `YAPCAP_ANTIGRAVITY_CLIENT_SECRET`. Defaults are the public Antigravity desktop client; scope includes `.../auth/aicode`. The `User-Agent` defaults to `DEFAULT_USER_AGENT` and can be overridden with `YAPCAP_ANTIGRAVITY_USER_AGENT` (trimmed; invalid header values fall back to the default); it is carried in `FetchEndpoints`.

## Usage
- `POST https://<host>/v1internal:loadCodeAssist` with `ideType: ANTIGRAVITY` (shared implementation in `gemini/code_assist.rs`) for tier and project, then `POST https://<host>/v1internal:retrieveUserQuotaSummary` with `{project}` (or `{}` without one).
- Each group's buckets become windows labelled by bucket `displayName` with `group` = group `displayName`; buckets sort `5h`, `weekly`, other within a group. `window` `5h`/`weekly` set 18000/604800 s. Used% is `(1 - remainingFraction) * 100`, clamped to 0-100. Headline prefers the first 5 h window, then the first weekly, else index 0. No windows is `NoUsageData`.
- Plan comes from `loadCodeAssist`'s effective tier id (`tier::effective_tier_id`) via `plan_label` (`free-tier` Free, `standard-tier`/`g1-pro-tier` Pro, `g1-ultra-tier` Ultra, else "Plan"); the tier id is saved to metadata after a successful fetch.
- Errors: 401 `Unauthorized`; 429 `RateLimited` (integer `Retry-After`); `TokenRefreshHttp` 4xx except 429 and `Unauthorized` require user action; 429/5xx and offline are transient. Non-load `GeminiError` variants are folded into `LoadCodeAssistParse`.

## Coupling
Changes to `gemini/code_assist.rs` or `google_oauth.rs` also affect this provider. Fixtures: `fixtures/antigravity/`.

## Tests
`cargo test providers::antigravity`.
