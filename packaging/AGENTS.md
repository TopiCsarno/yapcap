# Packaging

- `io.github.Ashex.Tanken.json`: Flatpak manifest (COSMIC base app, builds offline from `cargo-sources.json`, installs `tanken`, `resources/app.desktop`, `resources/app.metainfo.xml`, `resources/tanken.svg`).
- `cargo-sources.json`: generated vendored crate list for the offline Flatpak build.

## Keep in sync
- Regenerate `cargo-sources.json` whenever `Cargo.lock` changes.
- The app ID, binary name and install paths must match `Cargo.toml` deb/rpm assets, `resources/`, and `src/config.rs` `APP_ID`.
- The manifest's git source pins the upstream repo; update it on release along with the metainfo release entry.
- Flatpak `finish-args` grant the COSMIC settings daemon bus names needed for config access; removing them breaks config/state sharing. Legacy migration is intentionally skipped under Flatpak.
