# Provider Icons

Embedded with `include_bytes!` in `src/app/provider_assets.rs`; adding a provider means adding its files here and wiring them there.

- `<provider>.svg`: mono icon, rendered as a symbolic icon tinted by the theme. It must be a single-tone silhouette: no hard-coded colors; encode second tones as alpha/mask so the tint applies uniformly.
- `<provider>-color.svg`: optional brand-color art used by the Color icon style, taken from `@lobehub/icons-static-svg` (MIT). Providers without a color file (cursor, grok, openrouter, synthetic, zai, command-code, opencode-go) fall back to the mono icon.
- File names use the provider's slug (e.g. `opencode-go`, `command-code`).

Check a new mono icon on both light and dark themes.
