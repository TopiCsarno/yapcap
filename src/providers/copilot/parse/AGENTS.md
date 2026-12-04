# Copilot Parsing Tests

`tests.rs` pins `../parse.rs`: free/business/Pro+ fixtures from `fixtures/copilot/`, unmetered quota skipping, percent clamping, reset-date precedence and month-boundary window length (including January wrap and expired resets), overage text, token-based credits window and USD cost card, SKU-vs-entitlement plan badges, and `UnrecognizedResponse` detail strings. Run `cargo test providers::copilot::parse`.
