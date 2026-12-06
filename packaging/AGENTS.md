# Packaging

- `io.github.Ashex.Tanken.json`: Flatpak manifest (COSMIC base app, builds offline from `cargo-sources.json`, installs `tanken`, `resources/app.desktop`, `resources/app.metainfo.xml`, `resources/tanken.svg`).
- `cargo-sources.json`: generated vendored crate list for the offline Flatpak build.
- `aur/PKGBUILD`: AUR template for `cosmic-ext-applet-tanken-bin`, built from the release tarball. `pkgver` and the `SKIP` checksum are placeholders; the release flow's `aur-package` job renders it with the tag version and the published tarball digest, builds it with `makepkg`, and uploads PKGBUILD, `.SRCINFO`, and the package as the `cosmic-ext-applet-tanken-bin` artifact. Keep `depends` in sync with the deb `depends` in `Cargo.toml`.

## Keep in sync
- Regenerate `cargo-sources.json` whenever `Cargo.lock` changes.
- The app ID, binary name and install paths must match `Cargo.toml` deb/rpm assets, `resources/`, and `src/config.rs` `APP_ID`.
- The manifest's git source pins the upstream repo; update it on release along with the metainfo release entry.
- Flatpak `finish-args` grant the COSMIC settings daemon bus names needed for config access; removing them breaks config/state sharing. Legacy migration is intentionally skipped under Flatpak.
