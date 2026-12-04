# Popup Views

Pure `view` code for the popup window: functions of `AppState`, `Config`, detection, and login states that return `Element<Message>`. State changes happen only through `Message`s handled in `../mod.rs` / `../provider_actions.rs`. Entry point is `popup_content` in the parent `../popup_view.rs`.

## File map

- `../popup_view.rs` (sibling, not in this dir): popup shell (`popup_content`, header, body scroll rules), `ProviderLoginStates` / `DetailSelection` / `PopupContext` bundles, provider tab row with the 6-icon viewport (`PROVIDER_VIEWPORT_SIZE`), account-pager helpers (`account_page_next/previous`, `clamp_account_page`), shared surface/colour helpers (`component_*`, `card_meter_surface`), and shared account action buttons.
- `detail.rs`: the selected-provider screen: account pager, account header/status badge, usage windows (progress bars with pace markers via `meter_class`), cost/credit sections, empty and login-required states.
- `group_card.rs`: grouped-quota card with the pin button (`Message::TogglePinnedQuotaGroup`) that picks which group the panel shows.
- `badges.rs`: badge styles, plan badge, account-label truncation.
- `codex_reset.rs`: renders `codex_resets::PendingReset` phases for the `PopupRoute::CodexReset` screen.
- `settings.rs`: `manage_providers_view` (enable toggles and panel-visibility controls) and delegation to the pages below.
- `settings/`: general, about, and per-provider account pages.

## Gotchas

- Anything that can reorder `PopupRoute` handling must update `popup_content`'s `nav_row` match and `popup_body_view`; both match exhaustively on the route.
- `Settings` and `About` routes are not wrapped in a `scrollable`; others are (`popup_body_is_scrollable`).
- Popup width is fixed at 396 px (`popup_size_limits` in `../mod.rs`); wide content must wrap or truncate.
- Progress bars must use `meter_class` with `card_meter_surface` so contrast handling stays in `../meter.rs`.
- A new provider adds a field to `ProviderLoginStates` and a login-controls function under `settings/accounts/`.

## Tests

No dedicated test module; behaviour pinned in `../tests.rs`: account pager/viewport (`account_pager_*`, `provider_viewport_*`) and route/navigation tests. Run `cargo test app::tests::account_pager` and `cargo test app::tests::provider_viewport`.
