# Provider Icons

Embedded with `include_bytes!` in `src/app/provider_assets.rs`; adding a provider means adding its files here and wiring them there.

- `<provider>.svg`: mono icon, rendered as a symbolic icon. Symbolic rendering keeps only the alpha mask and tints it with the theme's text color, so fill colors are irrelevant and every opaque pixel becomes the same color. A second tone must be encoded as partial opacity (`fill-opacity`) or a mask cut-out, never as a different fill color (see `opencode-go.svg` and `synthetic.svg`).
- `<provider>-color.svg`: optional brand-color art used by the Color icon style, from `@lobehub/icons-static-svg` (MIT), except `kimi-color.svg`, an authored app-icon tile. Color art must stay legible on light and dark panels; providers whose brand is monochrome or whose color mark has no edge on light panels (cursor, grok, openrouter, synthetic, zai, command-code, opencode-go) have no color file and fall back to the mono icon.
- File names use the provider's slug (e.g. `opencode-go`, `command-code`).

Preview what a mono icon renders as with `magick -background none -density 300 <file>.svg -resize 96x96 -alpha extract -negate out.png`.
