# Resources

- `app.desktop`, `app-debug.desktop`: launchers (release and debug).
- `app.metainfo.xml`: AppStream metadata; its screenshot URLs pin a commit SHA of `resources/screenshots/`.
- `icon.svg`: application icon, installed as `io.github.TopiCsarno.YapCap.svg` by Flatpak, deb and rpm.
- `providers/`, `screenshots/`, `ui-prototype/`: see their own AGENTS.md.

Changing launcher/metainfo/icon names requires updating `Cargo.toml` asset lists and `packaging/`.
