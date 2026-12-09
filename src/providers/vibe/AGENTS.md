# Vibe Provider

- `mod.rs` exposes Mistral Vibe provider operations and parses the La Plateforme billing responses.
- `account.rs` manages labeled API-key accounts.
- `login.rs` implements API-key login and reauthentication, prefilled from `MISTRAL_API_KEY`.
- `storage.rs` reads and writes private API-key files; account metadata lives in COSMIC configuration.

Endpoints follow the official Mistral Vibe CLI (`mistralai/mistral-vibe`, `vibe/app_server/_billing.py`):
`GET {MISTRAL_API_BASE}/billing/subscription` and `GET {MISTRAL_API_BASE}/billing/budget` with
`Authorization: Bearer <Mistral API key>`. `fixtures/vibe/billing_responses.json` preserves the
response shapes consumed by `mod.rs`.
