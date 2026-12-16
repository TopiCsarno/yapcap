# Applet (panel rendering)

Builds what appears in the top panel: one cell per account flagged for panel display, each with a provider logo and/or bars and/or percent text. Popup rendering is in `../popup_view.rs` and `../popup_view/`.

## File map

- `mod.rs`: `AppletBarLayout` (primary/optional secondary fill percent), `applet_bar_layout`, per-cell `applet_indicator` (switches on `PanelIconStyle`), `provider_logo`, button sizing (`applet_button_size`, fallback size, percent cell width), `applet_settings` (initial window size before `AppModel` exists), and `select_provider`.
- `cells.rs`: `panel_cells` (state + config -> `PanelCell`s), `panel_indicator` (row of cells, or the app icon when empty), `panel_button_size`/`panel_cells_size`.

## Invariants

- Cell order: providers in `ProviderId::ALL` order, skipping disabled ones; within a provider, accounts follow `AppState::accounts_for` order, not the config flag order. Accounts flagged in config but unknown to state produce no cell; selected-but-unflagged accounts produce none either.
- A cell reads `account.snapshot`, falling back to the provider's `legacy_display_snapshot`; windows come from `UsageSnapshot::applet_windows()` (Cursor and Antigravity pick their windows specially).
- Bar length and the percent text both come from `usage_display::displayed_amount_percent`, which honours `UsageAmountFormat` (used/left). A missing snapshot gives two empty bars.
- Sizing is deterministic, not measured: the percent cell width is derived from the text `"100.0%"` (`applet_percent_cell_width`), so value changes never resize the panel.
- `applet_settings` computes the initial size from `registry::panel_account_count` for enabled providers; it must agree with `panel_cells` counts or the panel resizes right after startup.

## When you change X

- Cell content/width: re-run `tests/panel_cells.rs` (under `app::tests`); `tests.rs` also pins applet sizing.
- Bar visuals: the Settings preview (`panel_icon_preview` in `popup_view/settings/general.rs`) is a separate hand-built mock; update it in step.

## Tests

`cargo test app::tests::panel_cells`.
