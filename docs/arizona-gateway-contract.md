# Arizona gateway contract research

Investigated: 2026-10-25. Status: public contract reviewed; authenticated usage contract unresolved.

## Evidence and limits

This report combines current Arizona documentation, read-only unauthenticated HTTP requests, and user-supplied dashboard screenshots and response excerpts. No API keys, NetID passwords, or browser cookies were accessed. No authenticated requests were performed by the agent and no model inference requests were sent.

The screenshot establishes that the Personal Workspace card displays the user's spending against a dollar-denominated allowance. The page describes workspace-card usage as the user's own activity. It does not establish JSON fields, exact currency, reset time, or API-key access to that data. The user confirmed that the dashboard requires NetID login.

Public documentation source: [UA-AI2S/ai-assistant-docs](https://github.com/UA-AI2S/ai-assistant-docs). The repository tree response identified `241a87b461a9e2664a60263dc77972518626aa01`; the downloaded source archive identified its root as `UA-AI2S-ai-assistant-docs-241a87b`. Active `docs/` pages were treated as authoritative over `_archive/` material.

## Gateway URLs and model routes

| Purpose | Documented URL or configuration | Evidence boundary |
| --- | --- | --- |
| Dashboard | `https://ai-assistant.responsibleai.arizona.edu/home` | User screenshot; unauthenticated request leads to NetID login |
| OpenAI-compatible API base | `https://ai-assistant.responsibleai.arizona.edu/v1` | Use the base URL displayed by the selected workspace if different |
| Available models | `GET /v1/models` | Requires workspace API key; model names must match the workspace's available models |
| Chat inference | `POST /v1/chat/completions` | Documented; not called during research |
| Claude Code Bedrock base | `https://ai-assistant.responsibleai.arizona.edu/bedrock` | Replace the workspace base URL's trailing `/v1` with `/bedrock` |
| Alternative Anthropic-compatible base | `https://ai-assistant.responsibleai.arizona.edu` | Use only when directed by Arizona support; remove trailing `/v1` from workspace base |

The documentation establishes workspace-specific URL selection, not an exhaustive list of alternate hosts. Do not classify an arbitrary custom URL as Arizona solely because it ends in `/bedrock`. No exact Bedrock inference subroute or successful response was independently captured.

Sources: [API introduction](https://ai-assistant.responsibleai.arizona.edu/docs/api/getting-started/), [API troubleshooting](https://ai-assistant.responsibleai.arizona.edu/docs/api/troubleshooting/), [Claude Code setup](https://ai-assistant.responsibleai.arizona.edu/docs/api/api-key-claude/).

## Authentication and account lifecycle

The model API uses `Authorization: Bearer <workspace-api-key>`. Each workspace member has their own API key. Obtaining or regenerating it involves the dashboard, but that does not imply that NetID credentials should be handled by YapCap.

Claude Code's main setup uses:

| Variable | Meaning |
| --- | --- |
| `ANTHROPIC_AUTH_TOKEN` | Arizona workspace API key |
| `ANTHROPIC_BEDROCK_BASE_URL` | Workspace gateway Bedrock URL |
| `CLAUDE_CODE_USE_BEDROCK=1` | Select Bedrock mode |
| `CLAUDE_CODE_SKIP_BEDROCK_AUTH=1` | Let the gateway handle AWS authentication |
| `ANTHROPIC_DEFAULT_OPUS_MODEL`, `ANTHROPIC_DEFAULT_SONNET_MODEL`, `ANTHROPIC_DEFAULT_HAIKU_MODEL` | Exact workspace model IDs |
| `ANTHROPIC_MODEL` | Initial model selection |

Arizona instructs users to clear overlapping `ANTHROPIC_BASE_URL`, `ANTHROPIC_API_KEY`, and `AWS_BEARER_TOKEN_BEDROCK` values for this setup. The VS Code guide supports user-settings environment entries or a shared `~/.claude/settings.json` file.

The alternative Anthropic-compatible configuration uses `ANTHROPIC_BASE_URL` and `ANTHROPIC_API_KEY` with Bedrock settings cleared. It needs separate detection from the primary Bedrock configuration.

Current docs say removing a member invalidates their API key, and describe expired/deleted keys as authentication failures. Users and system administrators can regenerate keys; the key guide specifically says workspace administrators cannot. An instructor overview makes a broader administrator-regeneration claim, so use the specific key guide provisionally and seek clarification before implementing role-dependent behavior.

The public docs do not establish a default key expiration schedule, whether regeneration invalidates the prior key immediately, or whether existing keys stop working immediately at a workspace end date. Archived material discusses workspace end dates, but is insufficient to confirm current behavior.

Sources: [API key management](https://ai-assistant.responsibleai.arizona.edu/docs/api/api-key/), [workspace settings](https://ai-assistant.responsibleai.arizona.edu/docs/instructors/settings/), [VS Code setup](https://ai-assistant.responsibleai.arizona.edu/docs/api/api-key-claude-vscode/), [instructor overview](https://ai-assistant.responsibleai.arizona.edu/docs/instructors/getting-started/).

## Usage metrics and budget scope

| Metric or behavior | Established | Still needed |
| --- | --- | --- |
| Personal spending and allowance | Dashboard card displays both with a dollar sign | API fields, currency code, precision, and reporting delay |
| Personal allocation period | Monthly allocation; exhausted allocation can recover at next period | Exact boundary, timezone, and next reset timestamp |
| Shared workspace budget | Total workspace spending against an allocated maximum | API fields and budget period |
| Individual member scope | Usage tracked per member and counts against workspace budget | API relationship between key, member, and workspace |
| Member limits | Default per-member limit and custom overrides supported | Effective remaining allowance when both member and workspace limits apply |
| Exhaustion | Requests stop until budget resets or is raised | Usage response representation and all enforcement scopes |
| Token counts and rate limits | Inference errors can report rate limiting | Readable token totals, RPM/TPM quotas, and current utilization |

Do not assume a user's key spending equals the workspace total, or that a key-level maximum equals the effective member limit. Do not infer the reset timestamp from the word monthly, or infer a standard $200 allowance from one screenshot.

Sources: [Personal Workspace](https://ai-assistant.responsibleai.arizona.edu/docs/personal-workspace/), [platform overview](https://ai-assistant.responsibleai.arizona.edu/docs/about/), [workspace budget management](https://ai-assistant.responsibleai.arizona.edu/docs/instructors/settings/#budget), [budget errors](https://ai-assistant.responsibleai.arizona.edu/docs/api/troubleshooting/#budget-exceeded).

## Usage API investigation

No usage/account read endpoint was documented in the active Arizona documentation reviewed. This is a documentation gap, not evidence that such an endpoint is absent.

| Read-only request without credentials | Observation | Interpretation |
| --- | --- | --- |
| `GET /v1/models` | HTTP `401`, JSON `auth_error` | Live confirmation of API-key authentication boundary |
| `GET /key/info` | HTTP `302` to Arizona NetID identity provider | Does not establish endpoint existence or bearer-key support |
| `GET /openapi.json` | HTTP `302` to Arizona NetID identity provider | No public schema obtained at this path |
| `GET /home` | Redirects through NetID login | Dashboard session is separate from unauthenticated API access |

The first three observations were made with redirect following disabled. The dashboard request followed redirects and reached a WebAuth page. Sanitized evidence is in [Arizona fixtures](../fixtures/arizona/README.md).

### User-supplied browser evidence

The user inspected their authenticated browser's Network responses and supplied:

- A configuration response containing `LITELLM_BASE_URL` with the documented gateway origin, plus feature flags. It contains no spending or allowance fields.
- Next.js navigation/rendering response excerpts with no usage amounts in the supplied text. These do not establish an independently callable budget endpoint.
- A Network search screenshot with All selected, showing the displayed spending amount matched in the `home` document response, inside rendered HTML. This confirms that the server includes the amount in the page. The visible results do not identify a separate JSON usage endpoint or establish whether one exists.

Do not ask for the full HTML response or full browser request exports to pursue this finding. The useful next evidence is a documented member-key usage route or a targeted authenticated check of a candidate route. The observed HTML rendering path is not a supported API contract.

Arizona's error documentation explicitly references LiteLLM. Upstream LiteLLM documents `/key/info`, `/user/info`, and `/team/info` for spending; its examples use a management/master key. This provides candidate routes to discuss with support, but does not establish what Arizona exposes or authorizes for ordinary members. Do not request a master key or implement an upstream response schema as if it were Arizona's contract.

Source: [LiteLLM virtual-key spend tracking](https://docs.litellm.ai/docs/proxy/virtual_keys#spend-tracking). Arizona's deployed LiteLLM version and management permissions remain unknown.

## Documented inference error contract

These are documented inference behaviors, not verified usage-endpoint behaviors.

| HTTP status | Category or behavior |
| --- | --- |
| `401` | Missing/malformed key: `auth_error`; invalid/deleted key: `token_not_found_in_db`; expired key: `expired_key` |
| `401` / `403` | Upstream provider authentication can fail even when the Arizona key is valid; inspect error category |
| `403` | Model access denied at key, team, or user scope |
| `404` | Unknown API path can return `{"detail":"Not Found"}` |
| `422` | `budget_exceeded`; workspace, team, or key allocation exhausted |
| `429` | Busy model or rate limiting; honor `Retry-After` when supplied |
| `500` / `503` | Gateway/provider problems; `no_db_connection` is also documented |

Most error bodies contain `error.message`, `error.type`, `error.param`, and `error.code`. `param` can be null, the string `"None"`, a field name, or a shortened key; redact it before persistence. Documented upstream error text can include provider details, so do not log response bodies indiscriminately. Requests reaching a model can include an `x-litellm-call-id` response header.

The exact missing-key JSON was captured live. Other statuses are documentation-derived and were not induced. No usage endpoint polling limit or refresh-delay guarantee was found.

Source: [Arizona API troubleshooting](https://ai-assistant.responsibleai.arizona.edu/docs/api/troubleshooting/).

## Provisional implementation decision

Proceed with a separate Arizona provider design and configuration/account recognition. Keep usage explicitly unavailable until a normal member API key can retrieve verified spending and effective budget data. This is a provisional scope decision, not a finding that usage support is impossible.

Do not scrape dashboard HTML, store browser session cookies, use Anthropic OAuth as a substitute, or send paid model requests just to estimate account usage.

Before implementing a usage adapter, obtain:

1. A supported usage route accessible with a normal member key. The dashboard currently supplies the observed amount in session-authenticated HTML; no separate JSON route has been identified.
2. Confirmation of the usage route's authentication and read permissions, independently of dashboard session access.
3. Sanitized success and failure responses identifying key/member/workspace scopes and effective limits.
4. Currency and precision, reporting delay, reset period/timezone/timestamp, and supported polling frequency.
5. Key-expiration and regeneration invalidation rules, including workspace end dates.

The documented support contact is `ai-assistant-support@list.arizona.edu`. No message was sent. A support inquiry should ask whether ordinary member keys can read their spending, effective allowance, workspace budget, and reset time, and request the supported endpoint/schema and polling policy.
