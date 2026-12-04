# Cursor Provider

Cursor IDE subscription usage. Accounts are created by scanning the local Cursor IDE login (not an OAuth flow Tanken drives), then stored and refreshed by Tanken. Installation detection lives in `src/detection.rs`.

## Files
- `mod.rs`: re-exports and `system_active_account_id` (compares the IDE access-token user id to stored `token_id`); inline tests.
- `scan.rs`: reads the IDE `state.vscdb`, decodes the JWT, refreshes the token, fetches the email, and `confirm_scan` writes the account via `ProviderAccountStorage::replace_account`.
- `refresh.rs`: `fetch` (usage + identity requests with a session cookie, preflight and reactive refresh) and `normalize`.
- `identity.rs`: runtime account id prefix `cursor-managed:<storage id>` (`managed_account_id`/`managed_config_id`/`find_managed_account`) and `normalized_email`.
- `discovery.rs`: managed accounts that still have both metadata and tokens in storage, sorted by email.
- `maintenance.rs`: `upsert_managed_account` and `sync_managed_accounts` (email dedupe, id/layout normalization, selection id rewrite).
- `storage.rs`: managed dir path and id generation (`cursor-<fnv1a of email>` stable id, `cursor-<millis>-<pid>` for new).
- `types.rs`: unused legacy schema; not declared in `mod.rs`, so it is not compiled.

## Auth and storage
- Source of credentials: SQLite `~/.config/Cursor/User/globalStorage/state.vscdb` (host home), table `ItemTable` keys `cursorAuth/accessToken` and `cursorAuth/refreshToken`, opened read-only. Never write to it.
- Tanken copy: `<state>/tanken/cursor-accounts/<id>/{metadata,tokens}.json`; `tokens.token_id` holds the Cursor user id (JWT `sub`, part after `|`) and is what links a stored account to the IDE session.
- Auth is the cookie `WorkosCursorSessionToken=<user_id>%3A%3A<access_token>`. Refresh: `POST https://api2.cursor.sh/oauth/token` (JSON, public client id in `scan.rs`); refresh when within 5 min of expiry and once after a 401/403. `should_logout` or an empty token is `TokenRefreshLogout`; permanent failures (`TokenRefreshLogout`, 4xx except 429) are reported as `Unauthorized`; other refresh errors are tolerated on preflight and surfaced on the reactive retry.
- Tokens without `token_id` are treated as a raw cookie value and sent unmodified with no refresh.
- Account identity is the normalized (trimmed, lowercased) email. A re-scan with the same email replaces that account's storage.

## Usage
- `GET https://cursor.com/api/usage-summary` then `GET https://cursor.com/api/auth/me` (identity failures non-fatal unless the body fails to decode). Windows "Total", "Auto + Composer", "API" from `individualUsage.plan.{totalPercentUsed,autoPercentUsed,apiPercentUsed}`, all sharing the billing cycle (`billingCycleStart/End`) as reset and window length. Plan is `membershipType`.
- `Unauthorized` and `TokenRefreshLogout` require user action. Cursor has no transient or retry-after classification.

## Coupling
- Cursor is the only provider with `ProviderAccountAddAction::Scan`, the `Rescan` account action, background status refresh, and a custom `refresh_account_statuses` (in `adapters/cursor_adapter.rs`) that skips accounts already `ActionRequired` and otherwise classifies errors with `runtime::classify_auth_state`.
- Runtime account ids carry the `cursor-managed:` prefix while config ids do not; convert with `managed_account_id`/`managed_config_id`.

## Tests
Inline in `mod.rs`, `scan.rs`, `refresh.rs`, `identity.rs`, `maintenance.rs`. Run `cargo test providers::cursor`.
