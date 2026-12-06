# Applet (panel rendering)

Builds what appears in the top panel: one cell per account shown in the panel, each with a provider logo and/or bars and/or value text. Popup rendering is in `../popup_view/`; meter colours in `../meter.rs`.

## File map

- `mod.rs`: `PanelDisplayOptions`, `AppletBarLayout` (primary/optional secondary fill percent plus `UsageLevel`s), `applet_bar_layout`, per-cell `applet_indicator` (switches on `PanelIconStyle`), button sizing (`applet_button_size`, fallback size), `applet_settings` (initial window size before `AppModel` exists), and `select_provider`.
- `cells.rs`: `panel_cells` (state + config -> `PanelCell`s), `panel_indicator` (row of cells, or the app icon when empty), `panel_button_size`/`panel_cells_size`.
- `value.rs`: panel value text (percent / amount / both), worst-case text widths, fixed-width value cell.

## Invariants

- Cell order: providers in `ProviderId::ALL` order, skipping disabled ones; within a provider the active (first selected) account comes first, the rest keep `accounts_for` order, not the config flag order. Accounts flagged in config but unknown to state produce no cell.
- A cell reads `account.snapshot`, falling back to the provider's `legacy_display_snapshot`; windows come from `applet_windows_for_group(config.pinned_quota_group(provider))`.
- Bar length follows `displayed_amount_percent` (honours Used/Left); bar colour level always follows the used percent (`displayed_percent`), so "left" mode does not invert warnings. Exception: `applet_bar_layout` propagates `UsageLevel::Critical` to both bars when a weekly window (`window_seconds` >= `WEEKLY_WINDOW_MIN_SECONDS`, 6 days — Codex reports weekly limits within ±60 s of 7 days) has hit 100% used with its reset pending — the provider is unavailable; a shorter window hitting 100% colours only its own bar.
- Amount text falls back to the percent text when the snapshot has no `provider_cost`.
- Sizing is deterministic, not measured: every cell is as wide as the worst-case value text for the configured `PanelValueDisplay` (`applet_worst_case_value_text`), so text changes never resize the panel. `applet_value_cell_width_for_text` scales glyph width by font size relative to `APPLET_DEFAULT_FONT_SIZE`.
- `applet_settings` computes the size from `registry::panel_account_count` for enabled providers; it must agree with `panel_cells` counts or the panel resizes right after startup.

## When you change X

- Cell content/width: re-run both `tests/panel_cells.rs` and `tests/value_display.rs` (under `app::tests`); `tests.rs` also pins `applet_button_size` per icon style and percent-cell width.
- New panel setting: add it to `PanelDisplayOptions::from_config`; the Settings preview (`panel_icon_preview` in `popup_view/settings/general.rs`) is a separate hand-built mock that reuses `APPLET_*_BAR_GIRTH`, so update it when bar visuals change.

## Tests

`cargo test app::tests::panel_cells` and `cargo test app::tests::value_display`.
