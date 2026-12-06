# Changelog

All notable changes to Tanken (formerly YapCap) are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.1.0] - 2026-12-06

### Added

- Added Arch Linux AUR packaging (`cosmic-ext-applet-tanken-bin`), rendered
  from the release tarball by the release flow and published as a workflow
  artifact.

### Changed

- Changed panel bar colors when usage limits are hit: hitting a weekly limit
  now colors both bars to mark the provider unavailable, while hitting the
  five-hour limit still colors only its own bar.

## [1.0.0] - 2026-12-04

### Added

- Added COSMIC panel cells for every enabled provider's selected account, with an
  **In panel** checkbox per provider in Manage providers and per-account toggles
  to show additional accounts side-by-side.
- Added a **Set up** action for disabled providers in Manage providers that
  enables the provider and opens its account settings, so providers such as
  Z.AI that are not auto-detected are easy to add.
- Added Command Code usage tracking with browser sign-in, API-key and explicit
  CLI-credential import accounts, five-hour and weekly quota windows, and an
  extra-credits balance.
- Added Synthetic subscription usage tracking with API-key managed accounts,
  regenerating 5-hour request and weekly credit windows, and optional OpenCode
  key prefill.
- Added OpenRouter account credit and usage tracking with managed API keys,
  OpenCode key prefill, and per-key usage fallback.
- Added Codex banked-reset availability per account, deduplicated desktop alerts,
  and explicit two-step redemption that returns to the account after success.
- Added percent, amount, or both panel values and adjustable panel text size.
- Added Grok subscription usage tracking with browser OAuth, explicit Grok CLI
  credential import/restore, managed accounts, and host Active matching.
- Added Z.AI Coding Plan usage tracking with managed API keys, five-hour, weekly,
  and optional MCP windows, plus content-aware OpenCode key detection and prefill.
- Added Moonshot/Kimi Platform API fallback for Kimi accounts. When the Kimi
  Coding endpoint returns no usable usage data, YapCap queries
  `https://api.moonshot.ai/v1/users/me/balance` and shows the available balance
  (including a zero balance) as **Credits**.
- Added a provider icon style setting: brand-colored logos where the brand has
  colors, or monochrome logos that follow the theme's text color.

### Fixed

- Fixed invisible back-button text in the Kimi popup under light COSMIC themes
  by replacing the hardcoded white color with the theme's component foreground
  color.
- Fixed panel and popup usage bars that were nearly invisible on themes whose
  panel color is derived from the accent: bars are now outlined meters whose
  fill and outline are chosen to keep at least 3:1 contrast with the surface.
- Fixed monochrome provider logos following the desktop theme instead of the
  panel theme, which hid them when the panel used a different light/dark mode.

### Changed

- Renamed the app from YapCap to Tanken with a new logo, app ID
  `io.github.Ashex.Tanken`, and `tanken` binary. On first start Tanken copies
  YapCap's accounts and settings from `~/.local/state/yapcap` and the
  `io.github.TopiCsarno.YapCap` COSMIC config, rewriting stored account paths to
  the new state directory; the YapCap data is left untouched. Flatpak installs
  start fresh because the sandbox directory changes with the app ID.
- The Claude weekly window is now the primary panel value.
- Refresh every account shown in the panel instead of only the selected one.
- Usage bars turn warning- and danger-colored at 80% and 95% used when those
  colors stay legible on the surface.

## [0.6.0] - 2026-09-03

### Added

- Added Google Antigravity usage tracking with Google OAuth accounts, grouped
  Gemini and Claude/GPT quota windows, reauthentication, and multi-account
  support.
- Added Kimi for Coding usage tracking with API-key managed accounts, weekly and
  rate-limit windows, account reauthentication, and multi-account support.
- Re-added OpenCode Go usage tracking with API-key managed accounts and 5-hour,
  weekly, and monthly windows.
- Re-added optional one-time OpenCode `auth.json` credential discovery: compatible
  keys prefill Minimax, Kimi, and OpenCode Go forms, while Codex and GitHub
  Copilot offer explicit OAuth imports. OpenCode is not used as a live refresh
  or synchronization source.
- Added automatic provider detection with live re-detection, tri-state provider
  enablement, and first-run empty states that guide users to account setup.
- Added adaptive provider navigation, dedicated provider management, and
  detected-provider setup actions.

### Changed

- Improved provider usage meters, account matching, popup navigation, and usage
  amount handling across provider tabs.
- Redesigned provider account management with shared authentication and account
  lifecycle behavior across providers.

### Fixed

- Improved API-key account validation, popup sizing and transparency, account
  actions, and reauthentication badge wrapping.

## [0.5.2] - 2026-07-13

### Added

- Added Minimax usage tracking with API-key accounts.
- Added scoped Claude weekly-limit parsing.

### Changed

- Hardened multi-process refresh coordination, provider refresh backoff, and
  diagnostics.

## [0.5.1] - 2026-06-16

### Added

- Added shared runtime state and refresh coordination across panel instances.

### Fixed

- Updated Claude OAuth to use the working `claude.ai` token endpoint.

## [0.5.0] - 2026-05-19

### Added

- Added GitHub Copilot usage tracking with device-flow login, Free and paid
  quota support, and multi-account management.
- Added Gemini usage tracking with Google OAuth accounts.

### Fixed

- Preserved account selection after provider login.

## [0.4.0] - 2026-05-12

### Added

- Added managed authentication for Claude, Codex, and Cursor.
- Added multi-account usage rendering and concurrent provider refreshes.
- Added COSMIC configuration persistence and Flatpak packaging.

[Unreleased]: https://github.com/Ashex/tanken/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/Ashex/tanken/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/Ashex/tanken/releases/tag/v1.0.0
[0.6.0]: https://github.com/TopiCsarno/yapcap/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/TopiCsarno/yapcap/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/TopiCsarno/yapcap/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/TopiCsarno/yapcap/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/TopiCsarno/yapcap/releases/tag/v0.4.0
