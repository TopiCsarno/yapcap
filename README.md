<div align="center">

# Tanken

**A native COSMIC panel applet that tracks AI coding quota for Codex, Claude Code, Cursor, Antigravity, Gemini, GitHub Copilot, Minimax, Z.AI Coding Plan, Kimi for Coding, OpenCode Go, Grok, Synthetic, Command Code, and OpenRouter.**

<img src="resources/screenshots/screenshot-hero.png" alt="Tanken panel applet" width="780" />

[![CI](https://github.com/Ashex/tanken/actions/workflows/ci.yml/badge.svg)](https://github.com/Ashex/tanken/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/tag/Ashex/tanken?label=release&sort=semver)](https://github.com/Ashex/tanken/releases/latest)
[![License: MPL-2.0](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)

[Report a bug](https://github.com/Ashex/tanken/issues) · [Contributing](CONTRIBUTING.md)

Tanken is a fork of [YapCap](https://github.com/TopiCsarno/yapcap) by Tamás Csarnó (TopiCsarno).

</div>

---

## What it does

Tanken lives in your COSMIC panel and shows how much of your AI coding quota you've used — without sending anything to a third party. All data is fetched directly from provider APIs using accounts you add in Tanken. No telemetry, no cloud sync, no separate account needed.

## Highlights

- 🤖 **Providers**
    - **Codex** — 5h/weekly windows, usage credits, and banked reset availability
    - **Claude** — session/weekly/extra usage
    - **Cursor** — total, Auto/Composer, and API usage
    - **Antigravity** — grouped Gemini and Claude/GPT model quota (5h + weekly)
    - **Gemini** — Pro / Flash / Lite quota bars (OAuth accounts only)
    - **GitHub Copilot** — Free chat/completions, paid premium interactions, or credits and spend for token-based billing
    - **Minimax** — API key usage tracking
    - **Z.AI Coding Plan** — global personal quota with 5-hour, weekly, and optional MCP windows
    - **Kimi for Coding** — API key usage tracking with weekly and rate-limit windows, with a Moonshot Platform credit-balance fallback
    - **OpenCode Go** — API key usage tracking with 5-hour, weekly, and monthly windows
    - **Command Code** — extra credits and service-reported 5-hour/weekly limits with reset times
    - **OpenRouter** — account credits and spent balance via an explicitly added API key
    - **Grok** — subscription usage shown as a weekly window + available prepaid credits
    - **Synthetic** — subscription usage with regenerating 5-hour request and weekly credit windows
- 👥 **Multi-account support** — add, switch, and remove accounts per provider. The popup pages through stored accounts one at a time, while accounts marked for panel visibility can appear side-by-side as compact panel cells.
- 🔎 **Automatic discovery** — detected providers appear automatically, provider availability updates live, and an empty setup opens Manage providers. Gemini remains opt-in and must be enabled manually.
- 🔐 **In-app login** — guided browser login for Codex, Claude, Antigravity, Gemini, Copilot, and Grok; API-key forms for Minimax, Z.AI, Kimi, OpenCode Go, Synthetic, and OpenRouter; browser sign-in, API-key fallback, and explicit CLI import for Command Code; Cursor scans the local IDE state.
- 🔑 **OpenCode integration** — compatible keys can optionally prefill Minimax, Z.AI, Kimi, OpenCode Go, Synthetic, and OpenRouter forms; Codex and Copilot offer explicit OAuth imports. Credentials are copied only after confirmation and are never synchronized with OpenCode.
- ✅ **Active badge** — matches the host account for Codex, Claude, Cursor, Gemini, OpenCode Go, and Grok. Minimax and Kimi only mark legacy environment-source accounts when the corresponding environment key is present. Copilot, Antigravity, Z.AI, Synthetic, Command Code, and OpenRouter have no host Active badge.
- ⚙️ **Configurable panel** — logo+bars, bars only, logo+%, or %-only; percent, amount, or both values; adjustable panel text size; used/left toggle; relative or absolute reset times.
- 🔔 **Codex banked resets** — show available resets separately for each account, notify once when a new reset appears, and offer an explicit two-step, account-specific redemption flow.

## Screenshots

**Multi-provider panel (illustrative values).** This crop was provided by a user; account percentages and balances have been replaced with synthetic examples. No account credentials or live balances are included.

<img src="resources/screenshots/screenshot-panel-multi-provider-synthetic.png" alt="Tanken COSMIC panel showing multiple providers and accounts with illustrative percentages and credit amounts" width="875" />

<table>
<tr>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-codex.png" alt="Tanken popup showing Codex usage" />

</td>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-claude.png" alt="Tanken popup showing Claude usage" />

</td>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-cursor.png" alt="Tanken popup showing Cursor usage" />

</td>
</tr>
<tr>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-antigravity.png" alt="Tanken popup showing Antigravity usage" />

</td>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-gemini.png" alt="Tanken popup showing Gemini usage" />

</td>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-copilot.png" alt="Tanken popup showing GitHub Copilot usage" />

</td>
</tr>
<tr>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-minimax.png" alt="Tanken popup showing Minimax usage" />

</td>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-kimi.png" alt="Tanken popup showing Kimi for Coding usage" />

</td>
<td align="center" valign="top" width="33%">

<img src="resources/screenshots/screenshot-zoom-opencode-go.png" alt="Tanken popup showing OpenCode Go usage" />

</td>
</tr>
</table>

<table>
<tr>
<td align="center" valign="top" width="50%">

<strong>Settings — General</strong><br />
<img src="resources/screenshots/screenshot-settings.png" alt="Tanken General settings" />

</td>
<td align="center" valign="top" width="50%">

<strong>Settings — Accounts</strong><br />
<img src="resources/screenshots/screenshot-accounts.png" alt="Tanken account settings" />

</td>
</tr>
</table>

**COSMIC system theme** — Tanken follows your COSMIC system theme; the popup and panel pick up light or dark mode and accent colors from your desktop appearance settings.

<table>
<tr>
<td align="center" valign="top" width="25%">
<img src="resources/screenshots/screenshot-theme-dark-orange.png" alt="Tanken popup — dark theme, orange accent" />
</td>
<td align="center" valign="top" width="25%">
<img src="resources/screenshots/screenshot-theme-dark-blue.png" alt="Tanken popup — dark theme, blue accent" />
</td>
<td align="center" valign="top" width="25%">
<img src="resources/screenshots/screenshot-theme-light-blue.png" alt="Tanken popup — light theme, blue accent" />
</td>
<td align="center" valign="top" width="25%">
<img src="resources/screenshots/screenshot-theme-light-red.png" alt="Tanken popup — light theme, red accent" />
</td>
</tr>
</table>

## Install

### COSMIC Store (recommended)

Install **Tanken** from the COSMIC Store and receive automatic updates. 

If you prefer the command line and have the COSMIC Flatpak remote configured:

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install --user cosmic io.github.Ashex.Tanken
```

### apt (Debian/Ubuntu/Pop!\_OS)

```bash
sudo apt install ./tanken_*.deb
```

### rpm (Fedora/openSUSE)

```bash
sudo rpm -i ./tanken_*.rpm
```

Download packages from the [latest release](https://github.com/Ashex/tanken/releases/latest).

### From source

Requires COSMIC development dependencies, a Rust toolchain, and `just`. The [CI workflow](.github/workflows/ci.yml) lists the system packages used for Ubuntu builds. `just install` installs under `~/.local` and adds Tanken to the panel configuration.

```bash
git clone https://github.com/Ashex/tanken
cd tanken
just install
```

## Quickstart

1. After installing, go to COSMIC Settings app → Desktop → Panel → Configure panel applets
2. Add **Tanken** from the panel applet picker.
3. Click the panel button to open the popup. Detected providers appear automatically, except Gemini, which must be enabled manually.
4. Open **Manage providers** (the header's list icon) to enable any provider, including one that was not detected. Return to the popup and select its provider tab; use the arrow controls to reach tabs beyond the six visible slots.
5. Use the provider's setup action to add its first account. Once connected, **Manage accounts** on the account card opens account settings; the card's arrows switch between saved accounts.

## Accounts

Each provider supports multiple accounts. Select its popup tab and open **Manage accounts** on the account card, or use the setup action when no account has been added yet.

- **Add account** — starts Codex, Claude, Antigravity, Gemini, or Grok browser OAuth, GitHub Copilot device login, Minimax/Z.AI/Kimi/OpenCode Go/Synthetic API-key entry, or Cursor IDE scanning. Claude asks you to paste the browser's authorization code back into Tanken. Grok also offers explicit import from the Grok CLI.
- **Switch account** — select an account row or use the account card's arrows to change the active account shown in the popup. This does not switch the host tool's account or its Active badge.
- **Remove account** — deletes only Tanken's copy of the credentials. Provider accounts and host app configs are never touched.

Every enabled provider shows its selected account in the COSMIC panel as a
compact cell. To hide a provider from the panel, open **Manage providers** and
clear its **In panel** checkbox. To show additional accounts of a provider
beside its selected one, open **Settings → Accounts** and enable **Show this
account in the panel** for each extra account. If no provider is shown, the
panel shows the Tanken app icon. Disabling a provider clears its extra-account
marks, and re-enabling it does not restore them.

Providers that are not detected on this machine, such as Z.AI without an
OpenCode key, stay disabled until you set them up: **Manage providers → Set
up** enables the provider and opens its account settings to add a key.

Codex, Claude, Cursor, Antigravity, and Gemini keep at most one account per provider identity. Copilot keeps at most one account per GitHub numeric user id and displays the current GitHub username. Minimax, Z.AI, Kimi, and OpenCode Go use unique user-provided labels and reject duplicate API keys.

### Codex banked resets

Banked resets are **not** the same as purchased Codex usage credits or the automatic weekly reset. They are one-time benefits that may expire; [OpenAI explains their effect and eligibility](https://help.openai.com/en/articles/20001498-how-banked-codex-resets-work). Tanken reads availability for each configured Codex account from `GET /backend-api/wham/rate-limit-reset-credits`. In the Codex account detail, it shows the number available and the earliest expiry. When a new credit appears, a desktop notification is sent once per account and credit; the deduplication record is kept privately in that account's storage. Native desktop notifications require `notify-send`.

To use one, open that account in Tanken and choose **Use a reset…**. Tanken fetches the availability again, selects the credit expiring soonest, and shows the account, expiry, and a **second confirmation**. Only **Yes, use one reset** sends `POST /backend-api/wham/rate-limit-reset-credits/consume` with a unique idempotency key. A successful reset can change the weekly reset date. The success page returns automatically to the account after three seconds; **Done** returns immediately. A failed response never claims success, and a retry within the dialog reuses the same request key. No reset is consumed just by opening the applet, checking availability, or opening the confirmation.

The reset endpoints are part of the Codex backend and may change. The app never logs raw reset IDs or OAuth tokens; it stores only hashed credit fingerprints for notification deduplication. This redemption flow was verified with synthetic HTTP responses and manually with one real credit; the test suite does not consume credits.

### OpenRouter

Enable **OpenRouter** in Manage providers and add a management API key through the account form. Tanken reads account totals from `GET https://openrouter.ai/api/v1/credits` and, when that response is unavailable, attempts the per-key `/api/v1/key` endpoint. Account credit totals and spend are distinct from Codex banked resets. The key is stored privately under the Tanken account state directory; OpenCode's `openrouter` API credential may be used as a one-time prefill. No OpenRouter key or private profile is shipped with Tanken.

### Grok

Sign in through the browser or explicitly import credentials from `~/.grok/auth.json`. Restore repeats that import for an existing account. Tanken stores its own credential copy under `<state-root>/tanken/grok-accounts/<id>/` and refreshes managed tokens without writing back to the CLI. An imported access token without a refresh token eventually requires sign-in or another import. Detection uses the `.grok` directory/auth-file marker; it does not sign you in automatically.

Grok accounts and the host Active badge match by provider user ID, falling back to normalized email. Team metadata is stored but is not a separate account-identity key.

Usage comes from `https://cli-chat-proxy.grok.com/v1/billing?format=credits`. The parser prefers the shared subscription `creditUsagePercent`, falls back to the `GrokBuild` product percentage, and uses zero when neither is present. It labels the window **Weekly**, assumes a seven-day duration, and uses `currentPeriod.end` when supplied. These are the current parser's assumptions, not independently verified quota guarantees. Positive prepaid balances appear as available credits; parsed on-demand cap/usage data is not rendered as a Grok extra-usage meter.

### Z.AI Coding Plan

Enable **Z.AI Coding Plan** in **Manage providers**, select its popup tab, and enter
an API key through the account setup action. Tanken stores only non-secret account metadata in COSMIC
configuration; the key belongs to the Tanken-managed account directory under
`<state-root>/tanken/zai-accounts/<id>/api_key.txt`.

When adding or reauthenticating, Tanken may prefill a usable typed API key from
OpenCode's local `~/.local/share/opencode/auth.json`, checking `zai-coding-plan`
before `zai`. This is a
one-time read-only prefill: Tanken never writes to or synchronizes with
OpenCode, and it has no environment-key fallback. A key is stored locally after
save without remote validation.

Automatic Z.AI detection is content-aware: a usable typed API entry at either
OpenCode key is required; a bare auth file, malformed entry, or non-API entry is
not treated as detected.

Tanken reads the global personal Coding Plan quota from the fixed endpoint
`https://api.z.ai/api/monitor/usage/quota/limit`. The primary request uses
`Bearer <key>` and only a 401 receives one raw-key retry; 5xx responses are not
retried with raw authorization. Usage is shown as **5 Hour**, **Weekly**, and
optional **MCP** windows in that order. MCP has its own label and no assumed
calendar duration. An MCP-only response is valid, but the UI reports Coding
Plan usage as unavailable rather than fabricating token or weekly usage. OAuth,
alternate endpoints or hosts, region/team/promotional scopes, and fixed monthly
duration are not supported.

## Panel styles

Configured under **Settings** (the header's gear icon):

| Style | What's shown |
| --- | --- |
| Logo + bars | Provider icon and one or two compact usage bars (default) |
| Bars only | One or two usage bars, no icon |
| Logo + percent | Provider icon and the primary panel window as a percentage |
| Percent only | Primary panel window as a percentage only |

The panel normally uses the first two windows. Claude shows Weekly first and Session second; Cursor shows Total plus API usage; Antigravity uses the first two five-hour model-group windows when available. Without accounts on any enabled provider, the panel shows the Tanken icon.

## Display options

Also under **Settings**:

- **Usage format** — show quota as *used* (how much you've consumed) or *left* (how much remains).
- **Panel value** — percent, monetary amount, or both. Providers without monetary data fall back to percent.
- **Show all providers / Show all accounts** — independent switches: each visible account uses the selected panel style; when showing all accounts, each account is refreshed individually.
- **Panel text size** — adjustable from 8 to 24.
- **Reset time format** — relative durations (`Resets in 2d 4h`) or absolute local times (`Resets Wednesday at 8:25 AM`).
- **Auto-refresh interval** — how often Tanken polls the provider APIs in the background.

Popup usage bars include a pace indicator when the window has a duration and a future reset time: a vertical marker shows expected usage for the elapsed portion of the window so you can see at a glance whether you're running ahead or behind.

## Updates

Tanken checks GitHub for a new release on startup, retrying failed checks with backoff. If one is available, a red dot appears on the **About** info icon and a link to the release page appears on the **About** page. No automatic download or install.

The Flatpak build updates automatically through the COSMIC Store.

## Privacy

Tanken stores provider credentials under Tanken-owned account storage and calls provider APIs directly over HTTPS. Claude OAuth refresh uses Anthropic’s token endpoint. Codex login uses Tanken's own browser OAuth flow and loopback callback; it does not launch the Codex CLI. Release checks contact GitHub's API. Logs should never contain credentials, bearer tokens, or cookie values — if you find one leaking, please file a bug.

## Antigravity endpoint overrides

Tanken calls Antigravity's Code Assist API at `daily-cloudcode-pa.googleapis.com` with the user agent `antigravity/cli/1.5.18`, which is what makes every model quota group available. If Google changes either, set these environment variables for the Tanken process:

| Variable | Purpose |
| --- | --- |
| `TANKEN_ANTIGRAVITY_HOST` | Code Assist host name only, without scheme (for example `cloudcode-pa.googleapis.com`) |
| `TANKEN_ANTIGRAVITY_USER_AGENT` | `User-Agent` header value; invalid values are ignored with a warning |

## File locations

**Native** (typical XDG defaults):

| Path | Purpose |
| --- | --- |
| `~/.config/cosmic/io.github.Ashex.Tanken/v600/` | Settings (provider toggles, accounts, display options) |
| `~/.cache/tanken/snapshots.json` | Former cached usage state; current builds leave it on disk but do not load it |
| `~/.local/state/tanken/<provider>-accounts/` | Managed credential copies (`<provider>` is one of `codex`, `claude`, `cursor`, `antigravity`, `gemini`, `copilot`, `minimax`, `zai`, `kimi`, `opencode-go`, `command-code`, `openrouter`, `grok`) |
| `~/.local/state/tanken/codex-accounts/<id>/reset-notifications.json` | Private per-account banked-reset notification history and latest available count; no tokens or raw reset IDs |
| `~/.local/state/tanken/logs/tanken.log.YYYY-MM-DD` | Daily log output |

**Flatpak** (`io.github.Ashex.Tanken`): Tanken account state and logs live only under `~/.var/app/io.github.Ashex.Tanken/data/tanken/`. Old Flatpak snapshot caches under `~/.var/app/io.github.Ashex.Tanken/cache/tanken/` may remain on disk but are no longer active runtime state. The manifest mounts host `~/.config/cosmic` read-write for COSMIC app settings (not `xdg-config/cosmic`, for compatibility with Flatpak path resolution).

## Limitations

- COSMIC only. No GNOME, KDE, or tray fallback.
- **No Active badge for Copilot, Antigravity, Z.AI, or Command Code.** These adapters do not
  implement host-active-account detection. Selecting an account in Tanken does
  not establish which account an external tool is using.
- **Gemini OAuth only.** Add a Gemini account through Tanken's Google browser
  login. API-key and Vertex AI usage are not metered by this integration;
  Tanken's managed login is independent of the gemini-cli authentication mode.
- **One Gemini project per account.** Tanken uses the `cloudaicompanionProject`
  returned by Google's `loadCodeAssist`, or a `gen-lang-client` project found
  through Cloud Resource Manager when that field is absent. It does not display
  all GCP projects or offer a project picker.
- **Kimi uses API keys.** Add a Kimi for Coding account with its API key; an
  optional one-time prefill can come from OpenCode's local `auth.json`, but the
  file is never read during usage refresh.

## Contributing

Contributions are welcome, including AI-assisted ones. Open an issue describing
the problem and your proposed solution first; pull requests are accepted only
for accepted issues. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MPL-2.0 — see [LICENSE](LICENSE).
