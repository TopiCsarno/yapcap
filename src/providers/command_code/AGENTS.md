# Command Code Provider

Command Code balances and rolling limits via an API key, obtained by browser sign-in, a pasted key, or a read-only import of the Command Code CLI login. Error type `CommandCodeError` is defined here (`error.rs`), not in `src/error.rs`.

## Files
- `mod.rs`: `fetch`/`fetch_key`/`fetch_at`: `whoami`, then credits, then (optional) subscription.
- `usage.rs`: credits and subscription JSON to `UsageSnapshot`.
- `error.rs`: `CommandCodeError` with `requires_user_action`, `is_transient`, `rate_limit_retry_after_secs`; messages never carry response bodies or keys.
- `account.rs`: `api_key.txt` storage, key normalization, CLI import, discovery, id generation.
- `login.rs`: login state/events (Debug impls redact keys), `authenticate` for the three sources, `validate` (a real fetch), `commit` (duplicate and re-auth checks, then key write).
- `browser.rs`: loopback listener for browser sign-in.
- `callback.rs`, `callback/request.rs`, `callback/response.rs`: callback protocol, bounded HTTP request reader, and fixed responses.
- Tests: `tests.rs` + `tests/{balances,http,subscription}.rs` (usage parsing and HTTP contract), `login/tests.rs`, `browser/tests.rs` + `browser/tests/redirect.rs`, `callback/tests.rs` + `callback/tests/{form,request}.rs`.

## Auth and storage
- Key file `<state>/tanken/command-code-accounts/<id>/api_key.txt` via `ProviderAccountStorage` (0700/0600, symlinks rejected); account metadata (label, `provider_account_id` = Command Code user id) in COSMIC config. Account ids are `command-code-<nanos>`. Keys: trimmed, no whitespace/control characters, max 8192 bytes.
- No environment fallback and no host Active badge. CLI import reads `~/.commandcode/auth.json` (`apiKey`), read-only, size-capped at 64 KiB, error messages never echo file contents.
- Login always validates by fetching usage before saving. Duplicates are rejected when the user id or the key matches another saved account; a re-auth keeps id, label, and `created_at` and refuses to recreate a deleted target.
- Browser flow: open `https://commandcode.ai/studio/auth/cli?callback=http://127.0.0.1:<port>/callback&state=<64-hex>&mode=redirect`. Listener binds `127.0.0.1` ports 5959-5968, then an ephemeral port; each connection has a 5 s budget so idle clients cannot block the redirect, and the whole wait is 300 s. State comes from `/dev/urandom` (no fallback if unavailable).
- Callback rules (security-relevant): `POST /callback` only, JSON requires `Origin: https://commandcode.ai`, form posts allow absent/`null` origin; `state` must match; a form post gets a 303 to `/callback/complete?state=...` and the key is held until that completion request arrives (or 10 s elapse), JSON posts complete immediately; once a key is pending further posts get 409. Requests are capped at 16 KiB, reject transfer-encoding, ambiguous/duplicate headers, and duplicate form fields. Responses set CORS for the Studio origin, `no-store`, and a restrictive CSP.

## Usage
- Base `https://api.commandcode.ai`, bearer auth, redirects disabled, 30 s overall timeout; the shared client argument to `fetch` is ignored on purpose. `GET /alpha/whoami` (identity: user id, email, display name from org login/userName/name), `GET /alpha/billing/credits?orgId=<org>`, `GET /alpha/billing/subscriptions?orgId=<org>`.
- `credits.credits.purchasedCredits + freeCredits` becomes `provider_cost` ("credits", no limit). `windowLimits` (when `limited == true`) gives "5 Hour" (18000 s) and "Weekly" (604800 s) windows from `used/cap` with `resetAt` (RFC 3339 or epoch seconds/millis). If the balance is unreadable but windows exist the windows are kept; neither is `InvalidResponse`.
- Plan from an active/trialing/past_due subscription `planId` prefix (Provider, GOAT, Ultra, Max, Pro, Go, Teams Pro). Subscription failures other than 401/403 are ignored.
- Status mapping: 401 `LoginRequired`; 403 `AccessDenied`; 429 `RateLimited` (integer `Retry-After`); other non-success `Http`; unreadable body `InvalidResponse`; unreadable key file `Storage`. `LoginRequired`, `AccessDenied`, `Storage` require user action; timeouts, connection errors, 429 and 5xx are transient.

## Coupling
The UI login adapter is `src/app/login/flows/command_code.rs`; account registration is `adapters/command_code_adapter.rs`.

## Tests
`cargo test providers::command_code`; narrower: `providers::command_code::callback`, `::browser`, `::login`. Two tests in `tests/http.rs` are `#[ignore]`: a live read-only smoke test (`TANKEN_COMMAND_CODE_SMOKE_KEY`, real network) and an offline check that must run alone with `TANKEN_DEBUG_OFFLINE=1`.
