# Fixtures

Captured or synthetic provider API responses plus small Python `probe.py` scripts used to explore endpoints. Several are consumed directly by Rust tests via `include_str!("../../../fixtures/<provider>/...")` or path joins (e.g. `src/providers/claude/`, `copilot/device_flow.rs`, `cursor/refresh.rs`, `gemini/buckets.rs`, `antigravity/quota.rs`), so renaming or reshaping a file breaks those tests.

- Subdirectories with their own AGENTS.md: `antigravity`, `claude`, `codex`, `copilot`, `cursor`, `gemini`.
- `grok/billing_response.json`: Grok billing response sample used by `src/providers/grok/tests.rs`; no probe.
- `vibe/`: synthetic subscription and budget responses (`subscription_response.json`, `budget_response.json`) used by `src/providers/vibe/tests.rs`; no probe.
- `zai/`: sanitized synthetic quota responses documented in `zai/README.md` (slot mapping, percentage-vs-counter rules); not raw captures.

## Rules
- Never commit real tokens, emails, account IDs or personal data; sanitize new captures and keep the response shape the parser needs.
- Probes are manual dev tools, not run by tests.
- Find consumers with `grep -rn "fixtures/<provider>" src` before editing a fixture.
