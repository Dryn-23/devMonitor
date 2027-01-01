# DevMonitor 0.1.1 acceptance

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
