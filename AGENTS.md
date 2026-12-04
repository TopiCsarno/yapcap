# Tanken — agent guide

Tanken is a COSMIC panel applet (Rust, libcosmic/iced) that shows AI coding-provider
usage quotas as bars in the top panel, with a popup for details, accounts, and
settings. It is a fork of [YapCap](https://github.com/TopiCsarno/yapcap).

- App ID `io.github.Ashex.Tanken`, crate and binary `tanken`, repo `Ashex/tanken`.
- Contributions follow [CONTRIBUTING.md](CONTRIBUTING.md): an accepted issue comes
  before any pull request.
- Subdirectory `AGENTS.md` files hold local file maps, invariants, and test
  locations. Read the most specific one before editing there.

## Verify every change

```sh
cargo fmt
just check   # clippy --all-features --all-targets -D warnings
cargo test
```

All three must be clean before a commit. When several checkouts or worktrees build
at once, give each its own `CARGO_TARGET_DIR` (`RUSTC_WRAPPER=sccache` keeps it
cheap): cargo names this crate's artifacts identically across checkouts and judges
freshness by mtime, so a shared target dir can run another checkout's binary.

## Conventions

- No comments in source, except the `// SPDX-License-Identifier: MPL-2.0` header.
  Prefer clear names, small functions, and tests. Remove stale comments you touch.
- No `#[allow]`/`#[expect]` clippy exceptions by default; change the code,
  visibility, or module structure instead. Justify any unavoidable one in the
  commit and handoff.
- Files ~300 lines (soft); functions fit one screen. Split along real boundaries,
  moving tests to a sibling `tests.rs` when a module grows.
- Every user-facing string goes through Fluent (`fl!`) with keys in both
  `i18n/en/tanken.ftl` and `i18n/pl/tanken.ftl`. Polish calls a provider
  "usługodawca".
- Do not edit the template `justfile` unless explicitly asked.
- Commit messages carry no agent or AI attribution (no `Co-Authored-By`).

## Architecture

- `main.rs` runs `legacy_migration` first (before logging creates the state dir),
  then i18n and logging, then starts the panel applet (`COSMIC_PANEL_*` present)
  or a standalone window.
- `app/` owns `AppModel`, messages, panel cells (`applet/`), the popup
  (`popup_view/`), and refresh scheduling. The panel runs one applet process per
  output: `refresh_owner.rs` elects one refresh owner via a file lock, and
  `shared_state.rs` syncs runtime and refresh requests between processes through
  COSMIC config documents.
- `config.rs` defines the COSMIC config (`#[version = 700]`). All writes go through
  `AppModel::write_config`, which rebases the mutation on the on-disk config under
  `config-write.lock`; never assign `self.config` fields directly outside it.
- `providers/` implements each provider behind `interface.rs`; `registry.rs` and
  `adapters/` dispatch to them. `runtime.rs` fetches and persists usage.
- `account_storage/` writes per-account credentials under the state dir with
  restricted permissions.
- Panel visibility: each enabled provider shows its selected account
  (`selected_account_ids.first()`) unless the provider is in
  `panel_hidden_providers`; `panel_*_account_ids` add extra accounts. This is
  distinct from the host tool's Active badge (`system_active_account_id`).

## Data locations

| What | Path |
| --- | --- |
| Accounts, locks, logs | `~/.local/state/tanken/` (`logs/tanken.log.<date>`) |
| Settings | `~/.config/cosmic/io.github.Ashex.Tanken/v700/` |
| Cache | `~/.cache/tanken/` |

Managed-account settings store absolute paths into the state dir. Anything that
moves the state dir must rewrite them; see `legacy_migration.rs`.

## Tests

- Any test that touches XDG paths or env vars must hold
  `crate::test_support::test_env()` (or `env_lock()` for env-only reads). Without
  it, state and cache resolve to a per-thread scratch dir, never `~/.local/state`.
- COSMIC config in tests uses a per-thread temp root (`test_config_root`).
- App-level tests that mutate `app.config` and then send a message need
  `persist_config(&mut app)` first, because `write_config` rebases on disk.
- Run one area with a path filter, e.g. `cargo test app::tests::panel_cells`.

## Adding a provider

The compiler catches most `match` arms once the `ProviderId` variant exists. Add
by hand:

- `ProviderId` variant, `ProviderId::ALL` (append; keep existing order), `label`.
- Config: enablement, managed accounts, selected ids, and `panel_*_account_ids`
  fields with `Default`; `set_changed!` entries in
  `write_changed_config_entries`; string-keyed arms in `config/watch_update.rs`
  (unknown keys fall through silently; only panel keys have a guard test);
  accessors in `config/panel_accounts.rs`; an `AppPaths` accounts dir.
- Provider module, adapter, login flow and its `login_flow_tests`, detection
  markers, demo data in `demo_env`.
- Icons in `resources/providers/`: a single-tone `<id>.svg` (rendered as a
  symbolic silhouette) and, if the brand has color, `<id>-color.svg`.
- Fluent strings in en and pl, the README provider list, `app.metainfo.xml`, and a
  CHANGELOG entry.

## Debugging

- `TANKEN_DEMO=1 cargo run` (debug builds only) runs with synthetic accounts
  under its own app ID, `io.github.Ashex.Tanken.Demo` (`config::app_id()`), and
  refresh lock, `refresh-owner-demo.lock`, so it never touches the real config or
  competes with a running applet for refresh ownership. Demo data stays in
  memory; only startup migrations are written, to the demo config. Code that
  reads or watches COSMIC config at runtime must use `config::app_id()`, not
  `APP_ID`. `just install-demo` adds the demo applet to the panel next to the
  real one. Leaked `tanken-demo:` ids are stripped on the next normal start.
- Environment overrides read by the app: `TANKEN_ANTIGRAVITY_HOST`,
  `TANKEN_ANTIGRAVITY_USER_AGENT`, `TANKEN_ANTIGRAVITY_CLIENT_ID`,
  `TANKEN_ANTIGRAVITY_CLIENT_SECRET`, `TANKEN_OPENCODE_AUTH_PATH`, and the debug
  switches `TANKEN_DEMO`, `TANKEN_DEBUG`, `TANKEN_DEBUG_OFFLINE`, and
  `TANKEN_DEBUG_UPDATE_AVAILABLE`. Per-provider `TANKEN_*_TOKEN` variables exist
  only in the `fixtures/*/probe.py` scripts.
- Logs: `~/.local/state/tanken/logs/`. Credentials never appear in logs or error
  `Display` strings; keep it that way.

## Repository map

- `.github/` — CI and release workflows.
- `docs/` — development notes; `graphify.md` only for `/graphify` requests.
  Untracked local RTK notes may exist in `docs/RTK.md`.
- `fixtures/` — recorded provider API responses and probe scripts.
- `i18n/` — Fluent translations embedded into the binary.
- `packaging/` — Flatpak manifest and vendored Cargo sources.
- `resources/` — desktop entry, AppStream metainfo, logo, provider icons,
  screenshots, UI prototype.
- `scripts/` — screenshot utilities.
- `src/` — the application.

This is a single-context repo. Architecture decision records may be added under
`docs/adr/`.
