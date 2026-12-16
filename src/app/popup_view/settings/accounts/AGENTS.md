# Account Settings Components

Widgets for the per-provider accounts page built by `../accounts.rs`. They only render and emit `Message`s; persistence and login execution live in `../../../session.rs`, `../../../login/`, and `src/providers/`.

- `rows.rs`: account rows (selection marker, status badge, panel-flag toggle, account action icon buttons such as reauthenticate and delete). Which actions appear comes from registry-provided account facts (`ProviderAccountFacts`).
- `login_controls.rs`: one `<provider>_login_controls` function per provider (start, cancel, code/key entry, device-code copy, Cursor scan confirm) plus the status text helpers and the event-to-`Message` wrappers for key-entry providers. A new provider's login UI goes here and is called from `../accounts.rs`.
- `command_code_login.rs`: the Command Code form (browser sign-in, API key, CLI import), kept separate because it carries more state.
- `empty.rs`: the no-accounts card with the provider's primary add/import action.

## Gotchas

- Grok host-credential availability is read from disk at render time in `empty.rs` and in `../accounts.rs` (`grok::account::read_host_credentials`); account-row actions use registry facts instead. Do not copy the on-disk read into more render paths.
- Controls take an `enabled` flag: login/import buttons must be disabled when the provider is disabled.
