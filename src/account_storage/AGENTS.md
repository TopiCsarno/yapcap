# Account Storage

Shared on-disk persistence for per-provider accounts. Provider-specific token/snapshot schemas stay in provider modules; this module only stores them as generic JSON/text.

- `mod.rs`: `AccountStorage` (root dir, `account_dir`, create/replace/delete account, load/save `metadata.json`, `tokens.json`, `snapshot.json`), `validate_account_id` / `validated_account_dir` (path-traversal guard), JSON/text file read/write helpers, and `create_private_dir` / `set_private_file_permissions` / `write_json` / `read_json`.
- `tests.rs`: directory creation, permissions, serialization, replace/delete lifecycle, ID validation.

## Invariants
- Directories and files must stay owner-only (unix modes via `PermissionsExt`); tokens live here, so any new write path must go through the private helpers.
- Account IDs are validated before being joined to the root; never build account paths by hand.
- Writes are validated via `validate_account_files_for_write`; keep new file kinds routed through it.

## Tests
`cargo test account_storage`
