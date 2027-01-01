# DevMonitor

A small, always-on-top Windows widget for tracking developer account usage and GitHub contributions. Version 0.1.1 is an unsigned preview. The setup dashboard is 340 × 275 at the tested scale. Connected cards grow with their available readings.

![DevMonitor running on Windows with two setup shortcuts and an unconnected GitHub profile](docs/screenshots/dashboard.jpg)

## Run

Open `artifacts/DevMonitor_0.1.1_x64-setup.exe` for the per-user NSIS installation. Alternatively, extract `artifacts/DevMonitor_0.1.1_x64-portable.zip` and keep WebView2Loader.dll alongside devmonitor.exe. Both rely on Windows x64 and the WebView2 runtime. They share local preferences and the single-instance lock. There is no remote deployment.

Use the gear to manage accounts, automatic refresh, notifications and appearance. Drag the title or a border to move or resize. The keyboard recovery command is Ctrl + Alt + D. Choose Exit DevMonitor in Settings to stop background work.

## Connections

- **Codex** uses the official Windows npm CLI and dedicated app-server homes. Browser authorization is required. Personal and Project are displayed on the final dashboard. The Brave sign-in test confirmed three different account identities simultaneously. For an unlinked profile, select **Sign in with Brave** to open the OpenAI flow directly in Brave.
- **GitHub** uses GraphQL with the target Dryn-23 by default. The live calendar and six calculated statistics were verified on this host. New installations require a fine-grained public read-only token in Windows Credential Manager. See the [user guide](docs/USER_GUIDE.md).
- **Claude Desktop, Claude Code and Google Antigravity** are unavailable in this edition due to eligibility requirements. Disabled providers have no authentication or background operation.

Unknown values are omitted. The profile setup cards are shortcuts, with no synthetic account measurements. The application stores local data under `%LOCALAPPDATA%\app.devmonitor.widget`.

## Documentation

[Getting started](docs/USER_GUIDE.md) · [Authentication](docs/AUTHENTICATION.md) · [Provider evidence](docs/PROVIDER_FEASIBILITY_REPORT.md) · [Limitations](docs/KNOWN_LIMITATIONS.md)

[Architecture](docs/ARCHITECTURE.md) · [Database](docs/DATABASE_SCHEMA.md) · [Security](docs/SECURITY.md) · [Build instructions](docs/DEVELOPMENT_GUIDE.md)

[Test report](docs/TEST_REPORT.md) · [Performance](docs/PERFORMANCE_REPORT.md) · [Acceptance](docs/FINAL_ACCEPTANCE_REPORT.md) · [Changes](CHANGELOG.md)
