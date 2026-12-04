# Localization

Fluent resources embedded into the binary by `src/i18n.rs` (`rust-embed` on `i18n/`, `fl!` macro). `i18n.toml` at the repo root sets `fallback_language = "en"` and `assets_dir = "i18n"`.

- `en/`: source of truth and fallback.
- `pl/`: Polish translation; `pl/tanken.ftl` only, no AGENTS.md of its own.

Both locale files are named `tanken.ftl` because the loader binds the domain to the crate name; renaming either breaks loading.

Every new or removed message ID must be changed in `en` and `pl` together. `fl!` call sites referencing an ID missing from `en` fail at compile time.
