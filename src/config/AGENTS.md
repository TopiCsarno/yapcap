# Configuration

- `panel_accounts.rs` holds per-provider panel account flag accessors, their migration from selected accounts, and ID deduplication.
- `watch_update.rs` applies changed COSMIC configuration keys to the in-memory configuration. The application subscribes to configuration changes in `src/app/mod.rs`.

The parent `src/config.rs` defines the configuration entries and shared app ID; this directory contains its supporting modules.
