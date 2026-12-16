# Vibe Provider

- `mod.rs` fetches and parses Mistral Vibe usage from the La Plateforme billing endpoints, sharing `get_json` and `status_error`.
- `account.rs` manages labeled API-key accounts.
- `dotenv.rs` resolves `MISTRAL_API_KEY` from the process environment or `$VIBE_HOME/.env` (default `~/.vibe/.env`).
- `login.rs` implements API-key login and reauthentication (`api_key_source = "stored"`), prefilled via `dotenv::discover_api_key`.
- `storage.rs` reads and writes private API-key files; account metadata lives in COSMIC configuration.
- `tests.rs` covers fixture parsing, `initial_budget`, optional subscription reads, HTTP status classification, and dotenv parsing.

Endpoints follow the official Mistral Vibe CLI (`mistralai/mistral-vibe`, `vibe/app_server/_billing.py` and `_account.py`):
`GET {MISTRAL_API_BASE}/billing/subscription` (optional plan name) and `GET {MISTRAL_API_BASE}/billing/budget` with
`Authorization: Bearer <Mistral API key>`. `403` on `/billing/budget` maps to `VibeError::BudgetPermissionRequired`
(`see_org_inference_usage`), and `initial_budget <= 0` maps to `VibeError::NoUsageData`.
`fixtures/vibe/subscription_response.json` and `fixtures/vibe/budget_response.json` hold synthetic response samples consumed by `tests.rs`.
