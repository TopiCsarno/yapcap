# Gemini Provider

Gemini CLI / Code Assist quota via Google OAuth. Accounts are Tanken-owned; the gemini-cli's `~/.gemini/google_accounts.json` is read only to flag the system-active account.

## Files
- `mod.rs`: `fetch`/`fetch_at` orchestration (refresh, `loadCodeAssist`, project resolution, `retrieveUserQuota`, metadata/snapshot save). `FetchEndpoints` lets tests point every URL at a mock.
- `oauth.rs`: Gemini-specific `GoogleOAuthConfig` (the public gemini-cli installed-app client id/secret and scopes) over `../google_oauth.rs`; maps `GoogleRefreshError` to `GeminiError`.
- `login.rs`: browser PKCE login with a loopback listener on an ephemeral `127.0.0.1` port (redirect `http://localhost:<port>/oauth/callback`), `login_hint` for re-auth; `verify_reauth_email_match` guards targeted re-auth.
- `id_token.rs`: decodes (no signature check) the Google `id_token` for `email`, `sub`, `hd`, `name`.
- `account.rs`: email-based identity, dedupe, dir resync, `apply_login_account`.
- `code_assist.rs`: `loadCodeAssist`, `retrieveUserQuota`, and the Cloud Resource Manager project fallback (`gen-lang-client*` active project).
- `buckets.rs`: groups quota buckets into Pro/Flash/Lite windows.
- `plan_label.rs`: tier id + Workspace flag to plan label.
- `host_session.rs`: `system_active_account_id` from `google_accounts.json` `active` email.

## Auth and storage
- Storage: `<state>/tanken/gemini-accounts/<id>/{metadata,tokens,snapshot}.json`. Metadata additionally keeps `gemini_last_tier_id` and `gemini_last_cloudaicompanion_project`; `ManagedGeminiAccountConfig.hd` (Workspace domain from the id_token) is stored in config, not storage.
- Refresh when `google_oauth::needs_refresh` (within 5 min of expiry), plus one reactive refresh on 401 from either endpoint (at most one per fetch). Refresh-token rotation is stored.
- Re-auth must come back as the same email (case-insensitive).

## Usage
- `POST https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist` gives `tier_id` and `cloudaicompanionProject`; if the project is absent, `GET cloudresourcemanager.googleapis.com/v1/projects` is searched for an ACTIVE `gen-lang-client*` project, else `NoCloudaicompanionProject`.
- `POST ...:retrieveUserQuota {project}` returns buckets. Model ids classify by substring: `flash-lite` is Lite, `flash` Flash, `pro` Pro; unknown models are skipped. Per family the bucket with the lowest `remainingFraction` is the representative; used% is `(1 - remaining) * 100`, window length 24 h. Pro is hidden on `free-tier`. An exhausted family with no future reset is dropped. Windows are ordered Pro, Flash, Lite; none is `NoUsageData`.
- Plan: `free-tier` Free; `standard-tier` Workspace when `hd` is set else Pro; `legacy-tier` Legacy; otherwise "Plan".
- Errors: 401 is `Unauthorized`; 429 is `RateLimited` with integer `Retry-After`; other non-success are `LoadCodeAssistHttp`/`QuotaHttp`. `TokenRefreshHttp` 4xx (not 429) and `Unauthorized` require user action; 429/5xx and offline are transient.

## Coupling
Antigravity reuses `google_oauth.rs` and the same Code Assist shape; see `../antigravity/AGENTS.md`. Changing `google_oauth.rs` affects both.

## Tests
Inline in each file; fixtures in `fixtures/gemini/`. Run `cargo test providers::gemini`.
