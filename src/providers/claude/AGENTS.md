# Claude Provider

Claude subscription usage via Anthropic OAuth. Accounts are YapCap-owned; the host's `~/.claude.json` is read only to flag the system-active account.

## Files
- `mod.rs`: `fetch` (preflight refresh, usage request, one reactive refresh on 401, snapshot persistence) and `normalize`/extra-usage mapping.
- `limits.rs`: parses the newer `limits[]` array into per-model weekly windows (dedup by model id, else display name).
- `account.rs`: discovery, email-based identity matching/dedupe, `sync_managed_account_dirs`, `apply_login_account`. Tests in `account/tests.rs`.
- `login.rs`: PKCE login with manual code paste (no local listener); `commit_login` handles create/replace/targeted re-auth.
- `oauth.rs`: token-response parsing (`into_new_account` requires an account email) and refresh grant.
- `host_session.rs`: `system_active_account_id` from `~/.claude.json` `oauthAccount`.

## Auth and storage
- Client `9d1c250a-e61b-44d9-88ed-5944d1962f5e`; authorize `https://claude.ai/oauth/authorize`, token `https://claude.ai/v1/oauth/token`, redirect `https://console.anthropic.com/oauth/code/callback`; scope `user:profile`. The user pastes the `code#state` string shown by the page back into the UI (a pasted URL or `code=` query is rejected); the PKCE verifier doubles as the state token.
- Storage: `<state>/yapcap/claude-accounts/<id>/{metadata,tokens,snapshot}.json` through `ProviderAccountStorage`. Metadata carries email, account/org uuid and name.
- Refresh happens when expiry is within 5 min (a failure there aborts without calling the usage endpoint) and once after a 401. Save errors on refreshed tokens are ignored.
- Targeted re-auth fails if the signed-in email differs from the account's stored email (checked only when the stored account has one). Otherwise login matches an existing account by case-insensitive email and replaces it.
- System-active match: `accountUuid` against metadata `provider_account_id`; email fallback is used only when the file has no uuid.

## Usage
- `GET https://api.anthropic.com/api/oauth/usage` with `Authorization: Bearer` and `anthropic-beta: oauth-2025-04-20`. The stored token scopes must include `user:profile` or the call fails with `MissingProfileScope` before any request.
- Windows: `five_hour` -> "Session" (18000 s), `seven_day` -> "Weekly" (604800 s). If `limits[]` is non-empty it supplies the per-model weekly windows (only `group: weekly` / `kind: weekly_scoped` entries) and the legacy `seven_day_sonnet/opus/cowork` fields are ignored; otherwise those become "Sonnet"/"Opus"/"Cowork". `extra_usage` maps to `ExtraUsageState`, not `provider_cost`. No windows is `NoUsageData`.
- Identity: email from the response, falling back to stored metadata email. `plan` is always `None` today because `auth_from_tokens` sets `subscription_type: None`.
- Errors: `Unauthorized`, `MissingProfileScope`, and `TokenRefreshHttp` 4xx except 429 require user action. 429 becomes `RateLimited` with parsed integer `Retry-After`; `RateLimited`, refresh 429/5xx and offline refresh are transient.

## Tests
`cargo test providers::claude`. Fetch/refresh ordering tests (preflight vs. reactive, retry-once) are in `mod.rs`; they pin that a failed preflight never hits the usage endpoint and a second 401 is not retried.
