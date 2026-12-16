# Provider Icons

Embedded with `include_bytes!` in `src/app/provider_assets.rs`; adding a provider means adding its files here and wiring them there. File names use the provider's slug (e.g. `opencode-go`, `command-code`).

- `<provider>.svg` + `<provider>-reversed.svg`: mono pair. `provider_icon_variant()` picks the plain file on light themes and `-reversed` on dark themes (`cosmic::theme::is_dark()`). Used by codex, cursor, copilot, minimax, zai, kimi, opencode-go, command-code, grok.
- `<provider>-color.svg`: brand-color art used for both variants (no theme switch) by claude, gemini, antigravity; these providers have no mono pair.
- Icons are loaded with `icon::from_svg_bytes`; there is no user-facing icon style setting for provider logos (`panel_icon_style` only controls logo/bars/percent layout).
