# Legacy Login Helpers

`AppModel` methods that do not fit the `LoginFlow` trait. New providers should use `../flows/` instead.

- `code_entry.rs`: Claude authorization-code entry (`update_claude_login_code`, `submit_claude_login_code`, which re-wraps the submit task through `ClaudeLoginFlow` and replaces the abort handle) and Copilot device-code copy feedback.
- `cursor.rs`: Cursor has no `LoginFlow`: local scan/confirm/dismiss (`start_cursor_scan`, `confirm_cursor_scan`), reauthentication by rescan, and metadata/active-account sync from runtime state.
- `metadata.rs`: after a refresh, copies Codex/Claude identity metadata from runtime state back into managed-account config and clears `legacy_display_snapshot` once the provider is healthy.

Called from `../../session.rs` (`sync_metadata_after_refresh`, `sync_metadata_after_status_refresh`, `reauthenticate`) and from `Message` handlers in `../../mod.rs`. Adding metadata sync for another provider means a new arm in `session.rs`.

Tests: `app::session::tests` (metadata sync) and `app::tests::cursor_reauthentication_starts_local_rescan`.
