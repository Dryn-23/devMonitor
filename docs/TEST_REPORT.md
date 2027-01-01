# DevMonitor 0.3.0 regression report

Windows reboot and physical suspend are blocked by the selected test scope. Do not interrupt the machine. App-only checks use a clean exit, per-user upgrade and reopening via the single-instance path. Compare the ordered history through the backup cutoff, account bindings, original settings, foreground visibility, overdue reads and process ownership. The portable test uses an empty devmonitor.preview marker beside an isolated extraction. It selects a fresh temporary data directory, blocks credential and startup changes, and suppresses the scheduler. Normal portable execution shares per-user data.

## Preview regression checkpoint

All 43 original checks retained. The expanded run passed 27 frontend and 30 native tests, including both isolated CLI checks. Additions cover deliberate editing, independent preferences, calendar visibility, gaps, counter drops, conflicts, rate gating, reset confirmation after stale readings, paginated account isolation, CSV escaping, DPI geometry, style validation, quiet hours, history cleanup, blocked provider creation and update tags. ESLint, TypeScript and release Clippy with warnings denied passed. RustSec advisory RUSTSEC-2026-0752 was resolved for both lockfile versions. Three unmaintained non-Windows dependency warnings remain. npm audit found zero vulnerabilities.

## Installed preview verification

- **PASS** Local release run with 27 frontend tests and 30 Rust tests. No failures or ignored tests when run with `--include-ignored`. The optional CLI tests are omitted from hosted CI. Prettier, rustfmt, ESLint, Clippy and production build passed.
- **PASS** Verified SQLite backups at 466 and 524 records. Per-user NSIS update from 0.2.0 exited 0. The database file hash was identical before and after installation. Metadata and installed file report 0.3.0. The installed executable and ZIP executable differ in exactly three bytes, NSS versus UNK, corresponding to Tauri's NSIS bundle marker.
- **PASS** Personal, Project and GitHub refreshed after an app-only restart. All 524 records through the second backup cutoff matched in order. At the final recorded check there were 593 history rows, same original account binding digest, no changed original settings, integrity OK and one widget process. None of the prior eleven PIDs survived as earlier app processes. An additional disabled, hidden profile stayed unlinked.
- **PASS** Manual refresh displayed cached readings during synchronization and returned to live data. Settings, card actions, card editing, calendar collapse/reopen, Ultra, Light, OLED, original Dark and filtered analytics were exercised. CSV and JSON each contained 720 rows from one account. All 12 fields matched after normalizing text and empty fields. Confirmed no identity or conversation fields in the schema. Exports remain local.
- **PASS** Tray hide, single-instance recovery, unlocking click-through via Ctrl+Alt+D, then clicking Done. Ultra measured 340 × 164 with the saved 125% text preference. Dashboard returned to 340 × 436 in Detailed mode. Application stayed up for about 24 minutes before the deliberate restart. Startup and regular intervals were sampled separately.
- **PASS** The isolated ZIP ran by exact executable path, used its own temporary database, changed opacity from 100% to 80% and back, and logged a test notification request. The live database hash did not change. The application-ID launcher initially selected the installed executable, so that first launch was excluded from the ZIP test.
- **BLOCKED** Physical Windows restart and suspend were excluded by user choice. The automation surface did not expose the notification-area menu for a screenshot.
- **NOT TESTED** Physical network loss, Wi-Fi transitions, monitor removal, mixed-DPI changes, hardware resolution changes, real system notification delivery, destructive uninstall/reinstall, fresh browser authorization, multi-day operation and actual native Mica rendering. Offline recovery, clock jumps and a full day of stored samples were simulated.

---

# DevMonitor 0.2.0 regression report

Windows x64 build 26300, WebView2 159.0.4402.78, CLI 0.175.0. Checked 2027-01-01 on the local machine (UTC+08).

## Automated release checks

**43 passed, 0 failed, 0 skipped.** The original 13 UI and 16 Rust tests remain. The final run included two opt-in CLI tests in disposable homes. Both made unauthenticated reads. No Desktop account was opened.

| Check | Result | Evidence |
| --- | --- | --- |
| Vitest | 21 passed in two files | Original UI checks plus per-profile event updates, isolation, age/reset/stale/UTC deadlines, keyboard movement, opacity, heatmap, cached meters and inactivity hints |
| Rust release tests | 22 passed | Original checks plus CLI reuse policy, exclusive checkout, incremental persistence and scope, offline recovery, overdue jobs after a time jump and a simulated day |
| Static checks | Pass | ESLint, TypeScript, Rust formatting and Clippy with warnings denied |
| Production build | Pass | Vite, offline locked Rust build with the Tauri custom protocol and x64 NSIS packaging |
| Simulated background writes | Pass | Two profiles, 1,440 one-minute timestamps each. All 2,880 records kept. The last 96 samples per chart remained isolated. This is a database simulation. |

## Installed release

- **Upgrade and restart passed.** The 0.1.1 → 0.2.0 candidate update and subsequent final 0.2.0 installation both returned exit code 0. Each left the closed SQLite file byte-for-byte unchanged. The final installed binary matched the portable build apart from the three NSIS marker bytes. WebView2Loader.dll matched exactly. Both idle CLI children from the candidate exited when the widget closed.
- **Persistence passed.** Compared settings, account ID, provider, order, label, pin, hidden/collapsed/enabled flags, identity bindings and all 135 pre-upgrade history records by digest. The values matched after restart and live updates. SQLite reported integrity OK. The hidden disabled profile stayed disabled. The default browser and Desktop authentication were left alone.
- **Live reads passed.** At 11:41 local time, the final instance had run for more than 25 minutes. The first check counted 51 successful Codex samples across two distinct identities and six GitHub samples. Every sampled history row matched its account and provider. Successful Codex updates were 61–63 seconds apart and GitHub updates 301–302 seconds apart. Two windows, reset times and lifetime tokens were present per profile. The dashboard rendered a real 0% remaining reading. The six displayed GitHub statistics matched an independent calculation from all 370 returned days.
- **Layout passed.** At the saved 125% text size, Detailed with GitHub expanded measured 340 × 450 and collapsed measured 340 × 359. Ultra measured 340 × 212. The layout cycle, automatic resizing and calendar expansion were exercised on Windows. The profile order and opacity control were tested in the UI suite. The original Detailed layout and expanded calendar were restored.
- **Tray recovery passed.** The minimize button hid the dashboard. During 78.189 seconds, sample counts rose from 108 to 110 and 76 to 78 for the two Codex profiles. The second-launch action restored the same window with fresh readings. The right-click tray menu was not individually exercised.
- **Partial coverage.** The saved startup registration matched the installed executable. Start minimized, second-launch recovery and application restart were exercised. Offline → success and a forward time jump were exercised with deterministic tests. Windows itself was neither rebooted nor suspended. A physical network outage, full-day wall-clock run, mixed-DPI displays, forced credential expiry and a new Brave sign-in were not tested in this release. Existing sessions continued working.

The [performance report](PERFORMANCE_REPORT.md) describes full process-tree coverage. See the [acceptance report](FINAL_ACCEPTANCE_REPORT.md) for local captures.

---

# Earlier release verification log

Windows x64 build 26300, WebView2 159.0.4402.78. Tests ran across 2026-12-31 and 2027-01-01 UTC. PASS indicates an executed check within the listed scope.

## Automated

| Status | Check | Result |
| --- | --- | --- |
| PASS | Vitest with React Testing Library | 13 passed in one file. Includes threshold boundaries, countdown rollover, stale data, expired authorization display, UTC midnight, account order, pinning, hidden profiles, provider filters, two-column cards, ultra mode, missing tokens, zero values, empty-profile isolation and heatmap gaps and the Brave actions for new and unlinked profiles. |
| PASS | Rust release tests | 16 passed, including the normally ignored local Codex CLI probe. Tests cover registry exclusions, error boundaries, identity matching, window normalization, reset values, missing readings, invalid settings, retry delay, request timeouts, notification suppression, monitor clamping, GitHub periods and streaks, SQLite migration, account separation, retention, alert transitions, 96-sample history ordering, backup restore and private-activity exclusion from exports, a complete 371-day calendar and strict browser-login URL and retry checks. |
| PASS | TypeScript and Vite | Production bundling completed. No preview account data is embedded. |
| PASS | ESLint and Clippy | Frontend lint and release Clippy with all targets and warnings treated as errors passed. |
| PASS | Dependency checks | npm audit was clean. RustSec showed zero known vulnerabilities and three maintenance advisories after the SQLite upgrade. See [security findings](SECURITY.md). |
| PASS | Distribution | Installer and ZIP copied to the requested project. Both ZIP entries and copied files were verified by SHA-256. |

## Windows integration checks

The installed app and the portable build were exercised on the interactive Windows desktop. Screenshots are captures of the running application. No real AI quota was supplied as a fixture to the release.

| Status | Scenario | Observation |
| --- | --- | --- |
| PASS | Startup and sizing | Corrected the outer/client sizing feedback loop. Dashboard stabilized at 340 × 275, settings at 340 × 383, General at 340 × 541. |
| PASS | Drag, edge snapping and reset | The initial drag attempt failed. With the correction, the portable widget moved from (1594,14) to (1515,74), then snapped from x=1605 to x=1608 at width 312. Reset restored (1566,14) and width 340. |
| PASS | Resize and restart | Left-border resize stopped at 312. The next build restored the width and adjusted the dashboard height. |
| PASS | Pin state | Pin toggled off and on. Read back the persisted preference. Foreground z-order against full-screen applications was not exercised. |
| PASS | Opacity control | Applied 99% without a native error and restored 100%. Transparency was not instrumented optically. |
| PASS | Click-through recovery | Enabled it, observed the recovery banner, used Ctrl + Alt + D, verified the banner cleared and controls responded. |
| PASS | Hide and restore | Minimize removed the visible window. A second launch restored the same window ID. Explicit Exit stopped the process. Direct use of every tray command was not tested. |
| PASS | NSIS install | Per-user silent install exited 0. The EXE matched except for Tauri's expected three-byte UNK to NSS bundle marker. The loader matched exactly. |
| PASS | Uninstall and startup cleanup | On the first installed build, enabled the startup setting, confirmed the Run entry, exited and ran the generated uninstaller. It exited 0, removed both binaries, registration and the Run value, and preserved the SQLite file hash. The corrected build was packaged again, installed and launched. |
| PASS | GitHub without usable credentials | Connection showed Authorization required and no readings. |
| PASS | Codex discovery | Installed x64 app-server initialized under a disposable home and returned a null signed-out account. No existing session was used. |
| PASS | Live Codex readings | Two distinct users had separate timestamps and account keys. Manual and automatic refresh succeeded. Live credential expiry remains untested. |
| BLOCKED | Claude and Antigravity | No connection paths in this edition. |
| NOT TESTED | Hardware and connectivity changes | Physical multiple monitors, DPI transitions, sleep and resume, network adapter disconnect and reconnect, and extended background use. |
| NOT TESTED | Destructive or external cases | Optional permanent data removal, real notification delivery, actual Windows logon and automatic launch, and revoked live credentials. |

## Screenshots

The setup screenshots below use the default theme. A capture of the live dashboard is in `artifacts/connected-dashboard.jpg` on this computer and is excluded from Git. It contains real usage numbers.

![Dashboard](screenshots/dashboard.jpg)
![Settings](screenshots/settings.jpg)
![General settings](screenshots/general.jpg)
![GitHub authorization state](screenshots/github-setup.jpg)

## 0.1.1 follow-up on 2027-01-01 UTC

| Status | Scenario | Result |
| --- | --- | --- |
| PASS | Existing account continuity | Silent NSIS upgrade exited 0. Database SHA-256 was unchanged at upgrade. Startup honored the saved minimized preference. Launching again restored the single instance. Existing Codex readings and GitHub sync resumed. |
| PASS | Brave login | Windows used Chrome by default. The timed-out profile was unbound. The new explicit action opened the installed, publisher-signed Brave browser and the owner completed the OpenAI flow. An independent third Codex user ID was observed at 02:23 UTC. No identity strings were exported. |
| PASS | Refresh and isolation | Cross-checked manual refreshes at 02:14 UTC and scheduled updates afterward. Each history sample carried its own account ID and retrieval timestamp. Two profiles reported 5-hour and weekly limits. A third reported a 720-hour window. All returned reset timestamps and lifetime tokens. The later visible dashboard has Personal and Project, both connected. |
| PASS | GitHub GraphQL | Live response for Dryn-23 contained 370 consecutive UTC days through 2027-01-01. A separate local check summed the dates for today, week, month and year, then used runs of nonzero dates for current and longest streaks. All six matched. The activity sample included four commit IDs. |
| NOT TESTED | Live PR event | No pull-request entry was present in the sampled feed. There was no independent subscription dashboard comparison for the Codex readings. |

The browser and calendar regression tests include rejection of off-origin URLs, prevention of unattended sign-in, an explicit Brave retry, and 371 continuous days with rejection of a missing date. The final suite passed 13 UI and 16 Rust checks.
