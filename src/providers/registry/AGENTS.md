# Provider Registry Tests

`../registry.rs` is the runtime/UI entry point; it only dispatches to `adapters::adapter(provider)` and implements provider-agnostic account-id helpers (`toggle_account_selection`, `toggle_account_panel_flag`, `sync_selected_ids_with_discoveries`, `sync_panel_ids_with_discoveries`, `panel_account_count`). Selection is always single-id; panel flags are a list.

## Files
- `tests.rs` (large, ~1000 lines): registration for every `ProviderId::ALL`, capabilities, add/selection behaviour, discovery, delete, reconcile, and fetch dispatch.
- `account_facts_tests.rs`: `prepare_account_facts` contracts for Cursor (scan actions, status) and Claude (label and status policy).

## Notes
- Tests touching config or storage use `crate::test_support::test_env()`.
- Split `tests.rs` by behaviour area when adding a sizeable group rather than growing it.

## Tests
`cargo test providers::registry`.
