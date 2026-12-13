# Popup Views

Pure `view` code for the popup window: functions of `AppState`, `Config`, detection, and login states that return `Element<Message>`. State changes happen only through `Message`s handled in `../mod.rs` / `../provider_actions.rs`. Entry point is `popup_content` in the parent `../popup_view.rs`.

## File map

- `../popup_view.rs` (sibling, not in this dir): popup shell (`popup_content`, header, body scroll rules), `ProviderLoginStates` / `DetailSelection` bundles, provider tab row with the 6-icon viewport (`PROVIDER_VIEWPORT_SIZE`), account-pager helpers (`account_page_next/previous`, `clamp_account_page`), shared surface/colour helpers (`component_*`), and shared account action buttons (`account_action_button`, `account_add_button`, `account_import_button`).
- `detail.rs`: the selected-provider screen: account pager, account header/status badge, usage windows (progress bars with pace markers via `usage_display::usage_meter`; windows sharing a `group` are wrapped by `usage_group_card`), cost/credit sections, empty and login-required states.
- `group_card.rs`: grouped usage cards (`usage_group_card`) and the panel pin toggle button.
- `badges.rs`: badge styles, plan badge, account-label truncation.
- `settings.rs`: `manage_providers_view` (per-provider enable toggles) and thin wrappers delegating to the pages below.
- `settings/`: general, about, and per-provider account pages.

## Gotchas

- Anything that can reorder `PopupRoute` handling must update `popup_content`'s `nav_row` match and `popup_body_view`; both match exhaustively on the route.
- `Settings` and `About` routes are not wrapped in a `scrollable`; others are (`popup_body_is_scrollable`).
- Popup width is fixed at 396 px (`popup_size_limits` in `../mod.rs`); wide content must wrap or truncate.
- A new provider adds a field to `ProviderLoginStates` and a login-controls function under `settings/accounts/`.

## Tests

Tests are inline in `../popup_view.rs` and `detail.rs`; account pager/viewport and route/navigation behaviour is also pinned in `../tests.rs`. Run `cargo test app::popup_view`, `cargo test app::tests::account_pager`, and `cargo test app::tests::provider_viewport`.
