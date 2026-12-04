# Settings Views

The `PopupRoute::Settings`, `ManageProviders`, `ManageAccounts(provider)`, and `About` screens.

- `general.rs`: display and refresh settings (refresh interval, panel icon style with a hand-built preview, panel font size, value display, provider icon style, reset-time and usage-amount formats) as segmented controls; each control emits its `Message::Set*`.
- `about.rs`: version, update status/CTA, project links (`Message::OpenUrl`).
- `accounts.rs`: `provider_settings_view`, the per-provider page: enablement toggle, account list, add/login controls, picked from `registry::prepare_account_facts` and the provider's login state.
- `accounts/`: building blocks for that page.
- The parent `../settings.rs` holds `manage_providers_view` and thin wrappers that forward to these modules.

## Gotchas

- `panel_icon_preview` in `general.rs` is a mock of the panel, not the real applet renderer; keep it visually in step when bar/value layout changes in `../../applet/`.
- Settings changes are applied by handlers in `../../provider_actions.rs`; new settings need a `Message` variant, a handler using `write_config`.

Tests: no direct view tests; handler behaviour is in `app::tests` (`global_settings_messages_preserve_each_configuration_control`, `provider_management_routes_are_explicit_and_account_scoped`).
