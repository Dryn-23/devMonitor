# Changes

## 0.2.0 · Windows preview · 2027-01-01

- Reuse up to two isolated CLI processes for frequent reads, serialize ordinary Codex jobs and schedule work from account deadlines.
- Update one account per sync transaction and send incremental UI events. Keep the GitHub calendar stable across unrelated refreshes.
- Use native web animations, reset indicators and a slimmer Ultra layout. Add an opacity slider, keyboard reordering, tray sync control and a 340 px restore action.
- Add process-tree instrumentation, release measurements, isolation, recovery and simulated-day tests. Keep Claude and Antigravity unavailable under the applicable eligibility rules.

## 0.1.1 · Windows preview · 2027-01-01 UTC

- Added explicit Brave sign-in for new and unlinked Codex profiles. The default Windows handler is unchanged.
- Corrected the GitHub date bound to allow complete boundary weeks across years.
- Confirmed three concurrent Codex identities and independently checked all six GitHub calendar statistics.

## 0.1.0 · Windows preview · 2026-12-31 UTC

- Added a two-column dashboard, appearance controls, layout modes, provider filtering and local account management.
- Added isolated Codex app-server reads and GitHub calendar and activity adapters. Kept unsupported integrations disabled.
- Added SQLite migrations, numeric history, charts, JSON export, verified backups, background scheduling and optional notifications.
- Added tray control, startup preference, window persistence, DPI-aware sizing, edge snapping, opacity and click-through recovery.
- Fixed native resize feedback by using client dimensions. Replaced the drag region with captured pointer offsets and native cursor positioning. Added a reset action and synchronized startup display with the Windows Run value.
- Upgraded bundled SQLite following a RustSec finding. Built unsigned x64 NSIS and portable packages.
