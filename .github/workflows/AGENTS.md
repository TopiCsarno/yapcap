# Workflows

- `ci.yml`: on push to `main`/`dev` and on pull requests, runs `cargo fmt --all -- --check`, `cargo clippy --all-features --all-targets -- -D warnings`, `cargo test --all` on ubuntu-latest after installing system dev packages.
- `release.yml`: on a version tag, verifies the tag (minus `v`) equals the `tanken` package version in `Cargo.toml`, builds the release binary, then packages a tarball, `.deb` (`cargo-deb`), `.rpm` (`cargo-generate-rpm`), `checksums.txt`, and uploads them to the GitHub release. A `needs: release` `aur-package` job renders `packaging/aur/PKGBUILD` with the tag version and the published tarball digest, builds it with `makepkg` in an Arch container, lints it with `namcap`, and uploads `PKGBUILD`, `.SRCINFO`, and the built package as the `cosmic-ext-applet-tanken-bin` artifact.

## Keep in sync
- A version bump in `Cargo.toml` must precede tagging or the release job fails.
- The system packages installed in CI/release must match what the build needs (libxkbcommon, wayland, fontconfig, expat, freetype); update both workflows together.
- The tarball copies `resources/`, `README.md`, `LICENSE`; the deb/rpm asset lists live in `Cargo.toml`.
