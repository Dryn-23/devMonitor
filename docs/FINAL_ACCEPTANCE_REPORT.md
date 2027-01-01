# DevMonitor 0.2.0 acceptance

**Unsigned Windows preview, installed and running.** The target of 150 MB across the whole process tree remains open. Personal, Project and Dryn-23 continued syncing without another sign-in. All earlier history records and account settings were preserved. No remote push was made.

| Area | Status | Finding |
| --- | --- | --- |
| Source and packaging | Pass | Local x64 per-user NSIS update, installer exit 0, installed version 0.2.0, database unchanged during both installations |
| CPU and RAM | Partial | Full tree over matched 130-second runs. CPU 0.466% → 0.357%. Mean private working set 149.18 → 72.33 MiB. Summed working sets 521.81 → 276.17 MiB. Cold CLI launch still peaked above 1 GiB private. |
| Codex | Pass for existing sessions | Two distinct authenticated accounts. Each live refresh bound to its own profile. Brave login path covered by existing checks. No new sign-in requested. |
| GitHub | Pass | All six computed statistics matched the returned 370-day calendar. Expanded and collapsed states verified. |
| Claude and Antigravity | Unavailable | Provider eligibility rules prevent activation here. No account access, quota estimates, token inference or fake credit values. |
| Widget | Pass within tested scope | 340 px width, two AI cards per row, three layouts, auto height, collapsible calendar, opacity slider, drag and keyboard order, tray controls |
| Tests | Pass | 21 frontend and 22 Rust tests. The original 29 are included. ESLint, type check, release Clippy and production build passed. |
| Reliability | Partial | App restart, four refreshes while hidden and more than 25 minutes of live authenticated operation verified. Network recovery, time jumps and one day of database writes were simulated. A physical network interruption, Windows reboot, real sleep/resume and overnight run remain unverified. |

## Local deliverables

The release folder is `C:\Code\desktop\DevMonitor`. The installed executable is `C:\Users\Admin\AppData\Local\DevMonitor\devmonitor.exe`. Existing startup and start-minimized preferences remain enabled. To show the widget use Ctrl + Alt + D or open it again.

- [Windows installer](../artifacts/DevMonitor_0.2.0_x64-setup.exe) · [Portable x64 ZIP](../artifacts/DevMonitor_0.2.0_x64-portable.zip) · [SHA-256 checksums](../artifacts/0.2.0/SHA256SUMS.txt)
- [Performance and methodology](PERFORMANCE_REPORT.md) · [Regression results](TEST_REPORT.md) · [Provider feasibility](PROVIDER_FEASIBILITY_REPORT.md) · [Build guide](DEVELOPMENT_GUIDE.md)
- [Before](../artifacts/0.2.0/0.1.1-before.jpg) · [Detailed](../artifacts/0.2.0/0.2.0-dashboard.jpg) · [Collapsed GitHub](../artifacts/0.2.0/0.2.0-collapsed.jpg) · [Ultra](../artifacts/0.2.0/0.2.0-ultra.jpg)

Screenshots and raw performance files are local, outside Git. Live account readings vary across captures. The executable and archives are unsigned. Verify the installer hash before moving it to another machine.

```text
5E46EC73A0CC9275803DBE55BCFE11C42B2D808F2512CBE402F8C3B26C90196B  DevMonitor_0.2.0_x64-setup.exe
409F5BB73694B1B472AAAAD1C64160E64943E955DA9FFC1FE4D491CB74EB8A04  DevMonitor_0.2.0_x64-portable.zip
```

---

# Historical acceptance · 0.1.1

**Release decision · Preview only.** The Windows widget is installed. Three distinct Codex accounts were verified concurrently during the Brave login test. The final dashboard displays Personal and Project with the Dryn-23 GitHub calendar. Provider eligibility, memory and extended testing still limit release readiness. No signing claim is made.

## Locations

| Deliverable | Location |
| --- | --- |
| Source and local Git history | `C:\Code\desktop\DevMonitor` |
| Installed program | `C:\Users\Admin\AppData\Local\DevMonitor\devmonitor.exe` |
| Per-user installer | `C:\Code\desktop\DevMonitor\artifacts\DevMonitor_0.1.1_x64-setup.exe` |
| Portable package | `C:\Code\desktop\DevMonitor\artifacts\DevMonitor_0.1.1_x64-portable.zip` |
| Portable launch | `artifacts\portable\devmonitor.exe` with the adjacent WebView2Loader.dll |
| Checksums and measurements | `artifacts\SHA256SUMS.txt`, `artifacts\idle.json` and `artifacts\installed-idle.json` |
| Build workspace and local toolchain | `C:\Code\Software\DevMonitor` |
| Screenshots and documentation | [Verification log](TEST_REPORT.md) and [user guide](USER_GUIDE.md) |

## Acceptance matrix

| Phase | Status | Evidence and open issues |
| --- | --- | --- |
| 0 · Discovery | PASS | [Five-provider assessment](PROVIDER_FEASIBILITY_REPORT.md), installed versions, current CLI schemas, eligibility constraints and authentication boundaries documented. |
| 1 · Foundation | PASS | Compiled Windows x64 release. React, TypeScript, Vite, Tailwind, Motion, Zustand, Tauri 2 and bundled SQLite. Saved local Git checkpoints only. |
| 2 · Compact dashboard | PASS | 340 × 275 setup view, two columns, provider filters, three modes, settings, conditional metrics, calendar and compact states. The custom detailed live layout measured 340 × 454. The live screenshot is in artifacts/connected-dashboard.jpg outside Git. |
| 3 · Desktop controls | PASS | Drag, resize, bounds persistence, snapping, pin control, close and restore, click-through recovery, opacity input and startup registration exercised. Hardware-specific cases below. |
| 4 · Provider infrastructure | PASS | Registry and capability-aware actions, separate profiles, native authentication, identity binding, safe errors and per-account history. |
| 5 · Codex connected profiles | PASS | Observed independent user IDs and history keys, automatic and manual refresh, 5-hour, weekly and 720-hour windows, reset timestamps and lifetime token summaries. The explicit Brave login succeeded on the previously timed-out profile. Existing Desktop credentials were not used. |
| 6 · Claude Desktop and Code | BLOCKED | Ineligible consumer services. Disabled entries without authentication or usage retrieval. |
| 7 · Antigravity | BLOCKED | Ineligible service. No quota, credit or token adapter is enabled. |
| 8 · GitHub live verification | PASS | Dryn-23 returned 370 consecutive UTC dates, four recent commit IDs and repository activity. Independently computed daily, Monday-week, month, year and both streak metrics agreed with the app. No PR was returned in this sample. |
| 9 · Persistence | PASS | SQLite migration, history order and limits, restart, retention, backup restore, removal, JSON privacy, sample charts and account comparisons implemented. |
| 10 · Sync | PASS | Local tests for deadline, backoff, HTTP retry metadata, threshold crossings, resets and suppression. Per-account jobs and concurrency limit implemented. Live offline recovery and OS notification delivery still need verification. |
| 11 · Security review | PASS | Patched the bundled SQLite vulnerability. npm and RustSec found no known remaining vulnerability. Three non-Windows maintenance warnings remain. See [security review](SECURITY.md). |
| 11 · Idle CPU | PASS | Version 0.1.0 installed idle 0.0089% across 16 logical processors over 76.954 seconds. |
| 11 · Total memory | FAIL | Version 0.1.1 with live monitoring averaged 165.42 MiB of private resident memory and 524.86 MiB of summed working sets including shared pages. The process set changed during sync so an active CPU percentage is unavailable. See [measurement details](PERFORMANCE_REPORT.md). |
| 12 · Windows distribution | PASS | Unsigned per-user NSIS package and portable ZIP verified. Installed, launched and uninstalled the first package, preserving database contents and removing startup registration. Reinstalled the corrected package and verified launch. Upgraded 0.1.0 to 0.1.1, checked an unchanged database hash before launch and verified minimized startup and restoration. |
| Extended scenarios | NOT TESTED | Additional monitors, mixed scaling, sleep/resume, destructive data removal, live notification delivery, prolonged active provider sync and revoked-token handling. |

## Tests and release blockers

13 frontend and 16 Rust tests passed, including the signed-out CLI integration check. TypeScript, ESLint, Clippy and the release build passed. Initial packaging was blocked by a running executable. Closing the test copy and rebuilding resolved the file lock. Earlier resize and title-bar issues were reproduced, corrected and verified on the desktop.

Live accounts require the owner's authorization. DevMonitor does not calculate subscription balances from token totals, read AI conversation history or substitute example statistics. [Known limitations](KNOWN_LIMITATIONS.md) lists the available scope, unsupported metrics and remaining verification needs. No cloud infrastructure was deployed and no code was pushed.
