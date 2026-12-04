# GitHub Copilot Provider

GitHub Copilot quota via a GitHub device-flow token. Accounts are keyed by GitHub user id; there is no refresh token and no expiry tracking.

## Files
- `mod.rs`: `fetch`/`fetch_at` (load token, call usage endpoint, map HTTP status to `CopilotError`) and `sync_managed_accounts` (drops duplicate `github_user_id` entries).
- `account.rs`: matching by `github_user_id`, `apply_login_account` (replaces by id or user id, selects it), `resolve_account_target` (id `copilot-<github_user_id>`, keeps `created_at`).
- `device_flow.rs`: GitHub device-code request, token polling (`SlowDown` adds 5 s), identity lookup.
- `login.rs`: login state machine; `prepare_for_reauth` requires the same GitHub user id; `commit_validated_login` is shared with OpenCode import.
- `headers.rs`: client id, endpoint URLs, and the VS Code Copilot Chat header set (`apply_copilot_headers`). Version strings are spoofed client identity; update them together.
- `storage.rs`: `CopilotTokens { access_token }` and `CopilotMetadata` (github_user_id, login, timestamps) persisted through `ProviderAccountStorage` primitives, with symlinked dirs/files rejected before write.
- `opencode_import.rs`: restore from OpenCode entry `github-copilot` (uses its OAuth `refresh` value as the GitHub token; GitHub Enterprise `enterpriseUrl` entries are rejected); validates the token against `/user` and re-checks identity for targeted restores.
- `parse.rs`: usage JSON to `UsageSnapshot`; tests in `parse/tests.rs`.

## Auth and storage
- OAuth app client `Iv1.b507a08c87ecfe98`, scope `read:user`, endpoints in `headers.rs`. Storage: `<state>/tanken/copilot-accounts/copilot-<github_user_id>/{tokens,metadata}.json` (0600 files in 0700 dir).
- `fetch_at` special-cases the real accounts dir vs. an explicit test root; keep both paths when refactoring.

## Usage
- `GET https://api.github.com/copilot_internal/user` with Copilot headers. 401 and 403 and an empty stored token are `LoginRequired`; 429 is `RateLimited` (integer `Retry-After`); 5xx is `UsageHttp` (transient); other non-success is `UsageEndpoint`.
- Windows come from `quota_snapshots`, in order `premium_interactions`, `chat`, `completions`. Unlimited quotas (or `has_quota == false`, or entitlement 0 when `has_quota` is absent) are skipped. Used percent is `100 - percent_remaining`, else from entitlement/remaining. All windows share one reset: `quota_reset_date_utc` preferred over `quota_reset_date`; window length is derived from the previous calendar-month boundary (`None` if the reset is already past).
- Headline is premium, else completions, else the first window. `overage_count > 0` becomes the window's reset description.
- Token-based billing (`token_based_billing: true`) renames the premium window "credits" and adds a USD `provider_cost` (values divided by 100). Plan badge: known `access_type_sku` first (Free, Pro+, Business), then entitlement (300 = Pro, 1500 = Pro+; token-based ranges <=2000 Pro, <=10000 Pro+, else Max), else "Plan".
- A response with no metered quota is `UnrecognizedResponse` with SKU/login/billing detail only (no token content).

## Tests
`cargo test providers::copilot`; parser only: `cargo test providers::copilot::parse`. Parser fixtures come from `fixtures/copilot/`; keep every schema variant (free, business, Pro+, token-based) passing when changing `parse.rs`.
