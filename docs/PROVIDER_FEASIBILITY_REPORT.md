# Provider review for 0.3.0

Codex and GitHub use the existing official clients and identity checks. This release adds no permissions. Claude Desktop, Claude Code and Antigravity stay unavailable for eligibility reasons. The registry returns no method and native creation rejects those profiles. No background authentication is attempted for them. Codex exposes allowance windows and an optional lifetime count. No local sessions or model allocations are inferred. GitHub reports a bounded UTC calendar. The public release metadata check is anonymous and independent of the account credential.

# Provider feasibility

## 0.2.0 review · 2027-01-01

| Product | Evidence and scope | Release behavior |
| --- | --- | --- |
| Codex | [App-server account interface](https://developers.openai.com/codex/app-server/) and installed CLI 0.175.0 | Two independently bound profiles. Reusable local processes make fresh reads. The app checks identity again before publishing. |
| GitHub | Authenticated GraphQL with calendar and activity | One configured viewer. A verified calendar can contain a genuine zero. |
| Claude Desktop | [Anthropic describes session and weekly limits](https://support.claude.com/en/articles/11647753-how-do-usage-and-length-limits-work) that depend on plan and account. | Unavailable. No independent third-party consumer Desktop balance feed verified. |
| Claude Code | [Official field descriptions](https://code.claude.com/docs/en/statusline) distinguish session/context token statistics from optional time-window percentages and resets. | Unavailable. Local tokens cannot establish a remaining subscription allowance. No local data collected. |
| Antigravity | [Google documents model groups and limits](https://antigravity.google/docs/cli/commands/usage/) with remaining percentages or counts, reset time and conditional credit visibility. | Unavailable. A group limit is shared across models. Absent credits cannot establish a zero balance. |

[Anthropic eligibility](https://www.anthropic.com/legal/consumer-terms) and [Google eligibility](https://antigravity.google/docs/faq/) preclude these consumer connections here. The unavailable entries expose no sign-in, refresh, multi-account access or readings. The review used public documentation only. No private endpoints, cookies or provider credentials were accessed for these services.

The earlier investigation and validation history follows.

Verified against first-party documentation on 2026-12-31 UTC, 2027-01-01 on the Windows host (UTC+08). This is the pre-implementation assessment. It distinguishes the published interfaces from what was exercised on this machine. No real account data was requested during this investigation.

| Integration | Classification | Evidence and release boundary |
| --- | --- | --- |
| OpenAI Codex Desktop | PARTIALLY SUPPORTED | Published app-server reads match the installed CLI schema. Each real account requires authorization. Simultaneous isolated access requires further verification. |
| Claude Desktop | UNSUPPORTED | No documented direct consumer desktop usage feed identified. Consumer age eligibility also precludes a connection here. |
| Claude Code | UNSUPPORTED | Native metadata exists. This edition cannot connect to the age-restricted consumer service. |
| Google Antigravity | UNSUPPORTED | The official CLI supports structured quotas. Age eligibility precludes a connection here. No CLI was found on PATH. |
| GitHub | REQUIRES USER AUTHORIZATION | Calendar and activity fields verified in the published schema. No authenticated response for [Dryn-23](https://github.com/Dryn-23) was tested during discovery. |

## Live validation · 2027-01-01 UTC

The table above records the original discovery classifications. Owner-authorized tests subsequently verified two distinct Codex user IDs, independently timed refreshes and separate history. Each had real lifetime token and quota readings with reset timestamps. One returned 5-hour and weekly windows and one returned 720 hours. The Codex integration remains PARTIALLY SUPPORTED because complete Desktop session and token history are unavailable. The authenticated GitHub calendar, period totals and streaks are VERIFIED for Dryn-23. All six totals and streak statistics matched an independent recalculation over 370 continuous dates. A third distinct Codex login via Brave was later verified in 0.1.1. Recent commit identifiers and repository activity were returned. No PR event was available to check. See the [test report](TEST_REPORT.md).

## Local discovery

| Command | Observed result |
| --- | --- |
| `codex.cmd --version` | `codex-cli 0.175.0` |
| `codex.cmd app-server --help` | Installed binary labels app-server experimental. Lists stdio transport and schema generation. |
| `codex.cmd app-server generate-json-schema --out <temporary-directory>` | Succeeded with a new temporary `CODEX_HOME`. Inspected generated request and response types only. |
| `claude --version`, `claude --help`, `claude auth --help`, `claude auth status --help` | Claude Code 2.1.296. Help describes structured sign-in status. No account status was read. |
| `Get-Command agy,antigravity,gh` | No matches on this PATH. This does not establish that desktop applications are absent. |

The restricted shell denied full AppX inventory. An authorized, filtered package query then confirmed OpenAI.Codex 26.1218.14179.0 and Claude 20.3155.2.0. CLI versions do not identify the exact binaries embedded in desktop applications. No provider was logged in or out, no existing authentication files were opened, and no transcript, cookies, or browser traffic were used for discovery.

## OpenAI Codex

**Interface and authorization.** OpenAI documents [app-server](https://developers.openai.com/codex/app-server/) for client integrations. The default transport is stdio. A client sends `initialize`, waits for the response, then sends `initialized`. Managed ChatGPT sign-in supports browser and device flows. The server handles the local browser callback. The [authentication guide](https://developers.openai.com/codex/auth/) also describes API keys and alternative provider credentials, which must not be treated as evidence of a ChatGPT subscription. Use managed sign-in with explicit authorization and keep all credential handling outside the webview.

**Identity and isolation.** The installed `GetAccountResponse` allows a null account and an optional top-level `userId`. A ChatGPT account can include a nullable email, a plan and a workspace name. `requiresOpenaiAuth` describes a provider requirement and can be true for a signed-in account. Validate identity on each connection. A nickname is insufficient. Do not merge histories when identity is missing or changes. [App-server account methods](https://developers.openai.com/codex/app-server/) expose a current account. The installed schema showed no public account selector on the rate-limit or usage read.

The CLI and extension can share credentials. For an isolated connection, the safe candidate is a fresh app-owned directory per profile, a separate subprocess with [its own CODEX_HOME](https://developers.openai.com/codex/config-advanced/), and the [required keyring mode](https://developers.openai.com/codex/auth/), which must fail if secure storage is unavailable. The [0.175.0 source](https://github.com/openai/codex/blob/rust-v0.175.0/codex-rs/login/src/auth/storage.rs) scopes authentication storage to the home directory. This implementation detail does not guarantee simultaneous account support across versions. Reject links to existing homes and inherited credentials. Never adopt the default home, share tokens, force an active-account change or log out of an existing session. Two live accounts, independent refresh, expiration, reconnection, removal and an unchanged original Desktop session all require verification before claiming isolation.

**Data contract.** The following [documented fields](https://developers.openai.com/codex/app-server/) also appear in the installed schema.

| Read or notification | Supported interpretation |
| --- | --- |
| `account/read` | Current identity and authorization context. The optional managed refresh flag is distinct from a routine status read. |
| `account/rateLimits/read` | Account-level quotas. Prefer `rateLimitsByLimitId` when available. The legacy `rateLimits` view can duplicate one bucket. Preserve bucket identifiers and optional names. |
| `primary`, `secondary` | For each reported window, remaining percent is 100 minus a valid `usedPercent`. `windowDurationMins` and `resetsAt` can be absent. Resets are Unix seconds. Label a seven-day window only when its duration supports that label. A bucket may cover several models. |
| `account/usage/read` | Account token summaries such as `summary.lifetimeTokens` and optional `dailyUsageBuckets` with `startDate` and `tokens`. Missing fields remain unknown. These totals do not imply a particular desktop session, token split or remaining allowance. |
| `thread/tokenUsage/updated` | Per-active-thread metadata. No complete pre-existing local Desktop token history established. Do not read conversations to fill this gap. |
| `account/rateLimits/updated` | A connected server can notify clients of updates. The documentation does not guarantee immediate events for activity in an unrelated desktop process. |

**Refresh and constraints.** [Plan limits](https://developers.openai.com/codex/pricing/) can be shared and vary by plan. No numeric polling budget for these reads was identified. Use notifications when applicable, coalesce requests, back off on overload and stop for failed authorization. A product refresh target is not a provider guarantee. [OpenAI terms](https://openai.com/policies/terms-of-use/) include minimum-age and guardian permission requirements, restrict automated extraction and prohibit bypassing limits. Keep reads to explicitly authorized, documented client operations. Do not scrape usage screens, extract outputs, consume reset credits or route requests between accounts.

## Claude Desktop

[Anthropic's consumer terms](https://www.anthropic.com/legal/consumer-terms) require users to be at least 18 or the higher applicable minimum and restrict automated access. [Claude Code's legal guidance](https://code.claude.com/docs/en/legal-and-compliance) reserves subscriber OAuth for native applications. This edition provides no Claude sign-in, direct usage reads, background refresh or independent consumer connections.

[Anthropic describes shared subscription limits](https://support.claude.com/en/articles/11145838-use-claude-code-with-your-pro-max-or-ultra-plan) across Claude and Claude Code. Five-hour windows, weekly limits and additional model limits vary by plan. A reset displayed in a native interface does not establish an external API. No documented direct Desktop feed for those balances, resets, model usage, exact account-wide tokens or local session history was verified. No external polling rate was established.

## Claude Code

The same [consumer eligibility](https://www.anthropic.com/legal/consumer-terms) and [authorization restrictions](https://code.claude.com/docs/en/legal-and-compliance) apply. Native account status and usage have different meanings. [Status-line documentation](https://code.claude.com/docs/en/statusline) describes optional subscription percentages and Unix reset times for five-hour and seven-day windows on eligible plans. A window can disappear after reset. No universal model-specific allowance feed or authorized third-party multi-account polling contract was established.

Current-context input, output, cache reads and cache writes are local measurements. The input total already includes cache components. They cannot establish all-session or account-wide consumption. Session cost estimates are distinct from [organization API usage and billing](https://platform.claude.com/docs/en/manage-claude/usage-cost-api). Do not count a shared allowance twice. No session collection, API billing connection, background requests or transcript access are appropriate here.

## Google Antigravity

Google's [eligibility FAQ](https://antigravity.google/docs/faq/) excludes users under 18. The [service terms](https://antigravity.google/terms/) prohibit using Antigravity credentials outside its official runtime. Keep this provider unavailable with no connection, account switching, session access, background tasks or quota collection.

Google documents a [structured CLI quota report](https://antigravity.google/docs/cli/commands/usage/) for supported sign-ins. Model groups can have different limits with remaining percentages or counts and reset timing. [Plan and account differences](https://antigravity.google/docs/plans/) affect five-hour, weekly and model-specific visibility. Some enterprise and API-key contexts lack a comparable account summary. Session token measurements have a different scope. [Credit balances](https://antigravity.google/docs/cli/credits/) are described in the native interface. No guaranteed machine-readable credit balance, independent concurrent identities, cross-device exact token history or external polling budget was verified. No balances were retrieved or converted into tokens.

## GitHub

**Authorization.** [GraphQL requires authenticated requests](https://docs.github.com/en/graphql/guides/forming-calls-with-graphql) to `https://api.github.com/graphql`. A target username and an authenticated viewer are different identities. A [device flow](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps) requires the application's own registered client with that flow enabled. The [no-scope OAuth grant](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps) provides public read access. Another option is an explicitly supplied, public-read-only fine-grained token kept in OS credential storage. Never request repository writes, import arbitrary developer credentials or use another application's client ID. Different public profiles can be queried by a single authorized viewer. Separately authorized viewers require separate credentials and caches.

**Calendar and activity.** The [Users schema](https://docs.github.com/en/graphql/reference/users) exposes `user(login: ...).contributionsCollection`. Calendar weeks carry daily dates, contribution counts and relative contribution levels. Derive totals and streaks from these days only. Keep missing days unknown, bound the longest streak to the retrieved range and state the week boundary. Counts in `commitContributionsByRepository` describe daily commit activity per repository. `pullRequestContributions` provides dated PR activity. Neither is a substitute for daily calendar counts or a complete commit log.

[GitHub describes its profile graph in UTC](https://docs.github.com/en/account-and-profile/concepts/contributions-on-your-profile). Preserve returned calendar date strings. Local midnight may differ from GitHub's day boundary. Viewer permissions, SSO and profile settings affect visibility. The [contributions schema](https://docs.github.com/en/graphql/reference/users) describes optional `read:user` access for private and internal contributions. An anonymized restricted count is an aggregate. Do not subtract it from individual dates or promise a public-only calendar based on filtering repository names. Keep private details out of activity and exports unless specifically authorized.

**Background operation.** [GraphQL limits](https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api) normally allow 5,000 points per user per hour, shared across relevant clients. Costs and secondary limits vary. GraphQL errors can accompany HTTP 200. Respect `Retry-After` and `x-ratelimit-reset` when remaining points reach zero. Defer at least a minute for secondary throttling without guidance, then increase delays. Cache successful results and suspend retries on failed authorization. [GitHub terms](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service) prohibit excessive requests and sharing tokens to evade limits. AI session, weekly subscription, model and token quotas do not apply to contribution monitoring.
