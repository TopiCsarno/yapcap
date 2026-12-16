# Providers

Provider integrations: credential discovery/storage, login flows, usage fetching, and the adapter layer the runtime/UI call. Shared persistence is in `src/account_storage/`; config types (`Managed*AccountConfig`, `paths()`) are in `src/config.rs`; error enums and their classification are in `src/error.rs`.

## Layout
- `mod.rs`: declares modules; `adapters` is private, so callers go through `registry`.
- `interface.rs`: `ProviderAdapter` trait plus `ProviderAccountDescriptor`/`ProviderAccountHandle` (one variant per provider carrying its `Managed*AccountConfig`), `ProviderAccountFacts`, `ProviderCapabilities`, `ProviderLoginKind`, account actions.
- `registry.rs`: the only entry point for app code; free functions that dispatch via `adapters::adapter(ProviderId)`; also account selection/panel-id sync helpers.
- `adapters.rs`, `adapters/`: one `*_adapter.rs` per provider plus shared helpers (`reconcile_provider_account_descriptors`, per-provider `*_system_active_account_id`).
- `google_oauth.rs`: PKCE, authorize/token endpoints, and refresh shared by Gemini and Antigravity.
- `opencode_auth.rs`: reads OpenCode's `auth.json` (`api`, `oauth`, `wellknown` entries). Path: `YAPCAP_OPENCODE_AUTH_PATH`, else `~/.local/share/opencode/auth.json` under the host home. `OPENCODE_AUTH_CONTENT` (inline JSON) takes precedence over the file. Only used for explicit imports/prefills.
- One subdirectory per provider (`antigravity`, `claude`, `codex`, `command_code`, `copilot`, `cursor`, `gemini`, `grok`, `kimi`, `minimax`, `opencode_go`, `vibe`, `zai`), each with its own `AGENTS.md`.

## How a provider fits together
- Adapter methods: `discover_accounts` builds descriptors from config (never from the network), `sync_managed_accounts` repairs config at startup, `reconcile_provider_accounts` merges descriptors into `AppState` (selection, status, system-active id), `fetch_account` unwraps the matching `ProviderAccountHandle` variant (any other variant is `AppError::InvalidAccountHandle`) and calls the provider's `fetch`.
- Provider module `fetch` returns `Result<UsageSnapshot, <Provider>Error>`; `From<...Error> for AppError` in `src/error.rs` wraps it. Each error enum defines `requires_user_action` (drives `AuthState::ActionRequired` and the re-auth badge), `is_transient`, and for most providers `rate_limit_retry_after_secs`. Cursor and Codex have no retry-after.
- Credential storage is one of two shapes, both through `src/account_storage` (dirs 0700, files 0600 written with `O_NOFOLLOW`, account ids validated against path escape): token providers (codex, claude, gemini, antigravity, grok, cursor) store `metadata.json`/`tokens.json`/`snapshot.json` via `ProviderAccountStorage`; Copilot stores `tokens.json`/`metadata.json` with its own schema (`copilot/storage.rs`); API-key providers (kimi, minimax, opencode_go, vibe, zai, command_code) store a single `api_key.txt` per account and keep label/source metadata in COSMIC config. All live under `<state>/yapcap/<provider>-accounts/<id>/` (e.g. `opencode-go-accounts`, `command-code-accounts`). Never log or error-format token or key contents.
- API-key login UI state is shared in `src/key_authentication.rs` (`KeyAuthenticationAdapter`); the kimi, minimax, opencode_go, vibe and zai `login.rs` supply id generation, validation (unique label, unique key), account construction (`api_key_source = "stored"`), persistence, and key prefill (OpenCode `opencode.rs` or Vibe `dotenv.rs` reading `MISTRAL_API_KEY` / `$VIBE_HOME/.env`). Command Code has its own login because it also supports browser sign-in and CLI import.
- `ProviderCapabilities` is set explicitly by every adapter; only Cursor has `supports_background_status_refresh` and `requires_auth_prompt_on_auth_failure` true (it also overrides `refresh_account_statuses`). Cursor is also the only `ProviderAccountAddAction::Scan` provider.
- Env-var API keys: Kimi (`KIMI_API_KEY`), Minimax (`MINIMAX_API_KEY`), Mistral Vibe (`MISTRAL_API_KEY`) and OpenCode Go (`OPENCODE_API_KEY`, `OPENCODE_GO_API_KEY`) fall back to the env var at fetch time when no stored key exists. An account whose `api_key_source` is `env:<NAME>` is matched as system-active in `adapters.rs`; YapCap's own login always writes `api_key_source = "stored"`. Zai and Command Code have no env fallback.
- Provider-specific `YAPCAP_*` overrides exist only for Antigravity (`YAPCAP_ANTIGRAVITY_*`) and OpenCode auth (`YAPCAP_OPENCODE_AUTH_PATH`).

## When you change X, also update Y
- New provider (besides the root `AGENTS.md` checklist): variant in `ProviderId` (`src/model.rs`, incl. `ALL`), `ProviderLoginKind`, `ProviderAccountHandle`, `adapters.rs` (module, static, `adapter()` arm), `ProviderError` + `From` in `src/error.rs`, `AppPaths` and the `<provider>_enablement`/`<provider>_managed_accounts`/`selected_<provider>_account_ids`/`panel_<provider>_account_ids` fields in `src/config.rs` (plus `src/config/watch_update.rs`).
- New account action or capability: `interface.rs` plus the adapter's `discover_accounts`; the registry tests in `registry/tests.rs` enumerate `ProviderId::ALL`.
- New credential storage field: keep provider schemas in the provider directory; extend `ProviderAccountMetadata` only for genuinely shared data (it already carries Gemini/Antigravity tier hints).

## Tests
`cargo test providers::`; registry contract only: `cargo test providers::registry`. Anything touching env vars or XDG dirs must use `crate::test_support::test_env()`.
