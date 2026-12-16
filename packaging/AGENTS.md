# Packaging

- `io.github.TopiCsarno.YapCap.json`: Flatpak manifest (COSMIC base app, builds offline from `cargo-sources.json`, installs `yapcap`, `resources/app.desktop`, `resources/app.metainfo.xml`, `resources/icon.svg`).
- `cargo-sources.json`: generated vendored crate list for the offline Flatpak build.

## Keep in sync
- Regenerate `cargo-sources.json` whenever `Cargo.lock` changes.
- The app ID, binary name and install paths must match `Cargo.toml` deb/rpm assets, `resources/`, and `src/config.rs` `APP_ID`.
- The manifest's git source pins a `yapcap` commit; update it on release along with the metainfo release entry.
- Flatpak `finish-args` grant the COSMIC settings daemon bus names and `~/.config/cosmic` access needed for config sharing; removing them breaks config/state sharing.
