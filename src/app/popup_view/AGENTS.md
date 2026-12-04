# Popup Views

- `badges.rs` provides shared badge styles and account-label widgets.
- `detail.rs` renders the selected account card, account paging, status, and provider usage details.
- `group_card.rs` renders grouped quota cards with the pin-to-panel button.
- `settings.rs` renders provider enablement controls and delegates to the settings pages; the parent `src/app/popup_view.rs` owns the popup shell and navigation.
- `settings/` contains settings pages and account controls.
