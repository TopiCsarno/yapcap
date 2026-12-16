# YapCap — agent guide

YapCap is a COSMIC panel applet (Rust, libcosmic/iced) that shows AI coding-provider
usage quotas as bars in the top panel, with a popup for details, accounts, and
settings.

- App ID `io.github.TopiCsarno.YapCap`, crate and binary `yapcap`, repo
  `TopiCsarno/yapcap`.
- Contributions follow [CONTRIBUTING.md](CONTRIBUTING.md): an accepted issue comes
  before any pull request.
- Subdirectory `AGENTS.md` files hold local file maps, invariants, and test
  locations. Read the most specific one before editing there.
- Maintainer issue notes are local markdown files under the untracked `issues/`
  directory; contributors use GitHub issues as described in CONTRIBUTING.md.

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
  `i18n/en/yapcap.ftl` and `i18n/pl/yapcap.ftl`. Polish calls a provider
  "usługodawca".
- Do not edit the template `justfile` unless explicitly asked.
- Commit messages carry no agent or AI attribution (no `Co-Authored-By`).

## Architecture

- `main.rs` initializes i18n and logging, then starts the panel applet
  (`COSMIC_PANEL_*` present) or a standalone window.
- `app/` owns `AppModel`, messages, panel cells (`applet/`), the popup
  (`popup_view/`), and refresh scheduling. The panel runs one applet process per
  output: `refresh_owner.rs` elects one refresh owner via a file lock, and
  `shared_state.rs` syncs runtime and refresh requests between processes through
  COSMIC config documents.
- `config.rs` defines the COSMIC config (`#[version = 600]`). All writes go through
  `AppModel::write_config` (`app/provider_actions.rs`), which applies the mutation
  to a clone and writes only the changed entries (`write_changed_config_entries`);
  never assign `self.config` fields directly outside it.
- `providers/` implements each provider behind `interface.rs`; `registry.rs` and
  `adapters/` dispatch to them. `runtime.rs` fetches and persists usage.
- `account_storage/` writes per-account credentials under the state dir with
  restricted permissions.
- Panel visibility: the panel shows only accounts listed in a provider's
  `panel_*_account_ids` while that provider is enabled, and falls back to the app
  icon when none are listed. This is distinct from the popup's selected account
  (`selected_*_account_ids`) and the host tool's Active badge
  (`system_active_account_id`).

## Data locations

| What | Path |
| --- | --- |
| Accounts, locks, logs | `~/.local/state/yapcap/` (`logs/yapcap.log.<date>`) |
| Settings | `~/.config/cosmic/io.github.TopiCsarno.YapCap/v600/` |
| Cache | `~/.cache/yapcap/` |

Flatpak keeps state and cache under `~/.var/app/io.github.TopiCsarno.YapCap/`.
Managed-account settings store absolute paths into the state dir
(`account_root`, `config_dir`), so anything that moves the state dir must rewrite
them.

## Tests

- Any test that touches XDG paths or env vars must hold
  `crate::test_support::test_env()` (or `env_lock()` for env-only reads).
  `test_env()` points `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, and `XDG_CACHE_HOME` at
  a temp dir and clears `FLATPAK_ID`; without it, state and cache resolve to the
  real user directories.
- COSMIC config in tests uses a per-thread temp root (`test_config_root`).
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
- Icons in `resources/providers/` and their arms in `app/provider_assets.rs`:
  `<id>.svg` plus `<id>-reversed.svg` for dark themes, or a single
  `<id>-color.svg` brand icon used for both.
- Fluent strings in en and pl, the README provider list, `app.metainfo.xml`, and a
  CHANGELOG entry.

## Debugging

- `YAPCAP_DEMO=1 cargo run` or `just run-demo` (debug builds only) runs with
  synthetic accounts. Demo data stays in memory: `write_config` and runtime
  persistence skip disk while it is active. Startup still writes the real config,
  because `AppModel::init` persists enablement and panel-flag migrations and
  `registry::startup_sync` before the demo data is applied. Point
  `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, and `XDG_CACHE_HOME` at a temp dir when
  trying it. Leaked `yapcap-demo:` ids are stripped on the next normal start.
- Environment overrides read by the app: `YAPCAP_ANTIGRAVITY_HOST`,
  `YAPCAP_ANTIGRAVITY_CLIENT_ID`, `YAPCAP_ANTIGRAVITY_CLIENT_SECRET`,
  `YAPCAP_OPENCODE_AUTH_PATH`, and the debug switches `YAPCAP_DEMO`,
  `YAPCAP_DEBUG`, `YAPCAP_DEBUG_OFFLINE`, and `YAPCAP_DEBUG_UPDATE_AVAILABLE`.
  The ignored Command Code smoke test reads `YAPCAP_COMMAND_CODE_SMOKE_KEY`.
  Per-provider `YAPCAP_*_TOKEN` variables exist only in the `fixtures/*/probe.py`
  scripts.
- Logs: `~/.local/state/yapcap/logs/`. Credentials never appear in logs or error
  `Display` strings; keep it that way.

## Repository map

- `.github/` — CI and release workflows.
- `docs/` — research and local development notes; `graphify.md` only for
  `/graphify` requests. Untracked local RTK notes may exist in `docs/RTK.md`.
- `fixtures/` — recorded provider API responses and probe scripts.
- `i18n/` — Fluent translations embedded into the binary.
- `packaging/` — Flatpak manifest and vendored Cargo sources.
- `resources/` — desktop entries, AppStream metainfo, app icon, provider icons,
  screenshots, UI prototype.
- `scripts/` — screenshot and development utilities.
- `src/` — the application.

This is a single-context repo. Architecture decision records may be added under
`docs/adr/`.
