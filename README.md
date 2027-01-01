<div align="center">
  <img src="src-tauri/icons/icon.png" alt="DevMonitor pulse logo" width="88">
  <h1>DevMonitor</h1>
  <p><strong>Your AI usage and developer activity, at a glance.</strong></p>
  <p>Check when each Codex allowance resets and see your GitHub contributions<br>in a floating Windows widget that starts at 340 pixels wide.</p>
  <p>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/preview-v0.3.0-6366f1" alt="Preview v0.3.0"></a>
    <img src="https://img.shields.io/badge/Windows-x64-0078d4" alt="Windows x64">
    <img src="https://img.shields.io/badge/Tauri-2-155e75?logo=tauri&amp;logoColor=white" alt="Tauri 2">
    <img src="https://img.shields.io/badge/React-19-164e63?logo=react&amp;logoColor=61dafb" alt="React 19">
    <a href="docs/TEST_REPORT.md"><img src="https://img.shields.io/badge/0.3.0%20tests-57%20passed-188353" alt="57 tests passed for 0.3.0"></a>
  </p>
  <p>
    <a href="#installation">Installation</a> ·
    <a href="#screenshots">Screenshots</a> ·
    <a href="#features">Features</a> ·
    <a href="#providers">Providers</a> ·
    <a href="#performance">Performance</a> ·
    <a href="#architecture">Architecture</a> ·
    <a href="#security-and-privacy">Privacy</a> ·
    <a href="#development">Development</a> ·
    <a href="#verification-and-roadmap">Roadmap</a>
  </p>
  <img src="docs/images/dashboard.png" width="340" alt="DevMonitor Standard layout with two connected Codex cards and an expanded GitHub contribution calendar">
  <p><em>Standard layout · Two independent Codex profiles and one GitHub calendar</em></p>
</div>

> [!NOTE]
> **[Download the unsigned 0.3.0 Windows preview](https://github.com/Dryn-23/devMonitor/releases/tag/v0.3.0)** · Verify the SHA-256 checksum before opening the installer or ZIP. Windows may display a warning for unsigned software.

## Screenshots

<details>
<summary>Watch a 10-second tour of the new settings</summary>

![Settings, appearance, position and notifications in an isolated DevMonitor 0.3.0 session](docs/images/preview-030.gif)

The tour shows the settings in an isolated session with no connected accounts.

</details>

These screenshots come from a read-only build of DevMonitor 0.3.0. Hatched areas conceal private readings and a profile name.

<table>
  <tr>
    <td align="center" width="50%"><img src="docs/images/ultra-compact.png" width="340" alt="Ultra layout showing one allowance and a reset timer per profile"></td>
    <td align="center" width="50%"><img src="docs/images/github-contributions.png" width="340" alt="Detail of the expanded GitHub section with daily contribution cells, yearly count and streak"></td>
  </tr>
  <tr>
    <td align="center"><strong>Ultra</strong><br>One allowance per card and a single GitHub row. This capture measures 340 × 167 px.</td>
    <td align="center"><strong>Contributions</strong><br>Expand the calendar and hover over a day to see its UTC date and count.</td>
  </tr>
  <tr>
    <td align="center" width="50%"><img src="docs/images/account-management.png" width="340" alt="Accounts panel with connection states, order controls and unavailable providers"></td>
    <td align="center" width="50%"><img src="docs/images/appearance-settings.png" width="340" alt="Appearance settings for theme, opacity, text size, corner radius, density, animations and accent"></td>
  </tr>
  <tr>
    <td align="center"><strong>Accounts</strong><br>Manage connections, change the order or restore a hidden card.</td>
    <td align="center"><strong>Appearance</strong><br>Adjust readability and density to suit your desktop.</td>
  </tr>
</table>

## Features

| What you want to see | Where to look |
| --- | --- |
| Which account has room left? | Each card shows remaining allowance, provider reset times and lifetime tokens when available. A spinner marks a refresh. Stale readings carry a warning. |
| How has usage changed? | Open **Details → Recent readings** with cached readings enabled. Pick a metric to chart up to 96 samples, oldest first, and compare the latest values across accounts. |
| How active was this month? | Open **GitHub** for daily, weekly, monthly and yearly counts, current and longest streaks, and recent activity. Calendar days use UTC and weeks start on Monday. |
| What stays on screen? | Switch between **Standard**, **Ultra** and **Detailed**. Pin, collapse or hide cards. Choose Edit layout to drag and reorder within a pin group or focus a card and press <kbd>Alt</kbd> + <kbd>←</kbd> / <kbd>→</kbd>. |
| When does it refresh? | Automatic checks run no more often than every 60 seconds for Codex and 300 seconds for GitHub. Adjust intervals, pause sync or enable optional alerts in Settings. |

Use **Settings → Analytics** for time ranges, observed token changes, remaining allowances and CSV or JSON exports. **Position** offers eight anchors and custom placement. Choose a dashboard density, OLED or custom colors and optional quiet hours. **About** can check public GitHub releases once a day when enabled. Installation remains manual.

## Providers

| Provider | 0.3.0 status | Data source and scope |
| --- | --- | --- |
| OpenAI Codex | **Connected and tested** | The [Codex app-server](https://developers.openai.com/codex/app-server/) supplies account limits, reset timestamps and optional lifetime token counts for each authorized profile. |
| GitHub | **Connected and tested** | [GitHub GraphQL](https://docs.github.com/en/graphql/guides/forming-calls-with-graphql) supplies the contribution calendar and activity for one selected profile through one authorized viewer. |
| Anthropic Claude | **Unavailable** | Eligibility restrictions apply to Claude Desktop and Claude Code. Sign-in and polling are disabled. |
| Google Antigravity | **Unavailable** | Eligibility restrictions apply. No quotas or credit balances are collected. |

Missing values stay unavailable. A real zero is shown as zero. Lifetime token counts are cumulative account readings. Summing successive snapshots would double-count usage. See the [provider review](docs/PROVIDER_FEASIBILITY_REPORT.md) for scope and limitations.

## Installation

**Requirements** · Windows x64 with the Microsoft Edge WebView2 Runtime. The preview was verified on Windows 11 build 26300. Earlier Windows versions have not been verified. Codex monitoring also needs the official Windows x64 npm installation of the Codex CLI. The tested version was 0.175.0.

Choose a package from [Releases](https://github.com/Dryn-23/devMonitor/releases/tag/v0.3.0) or [build it locally](#development). In PowerShell use `Get-FileHash -Algorithm SHA256 .\DevMonitor_0.3.0_x64-setup.exe` and compare the result with `SHA256SUMS.txt`.

| Package | How to run |
| --- | --- |
| `DevMonitor_0.3.0_x64-setup.exe` | Run the NSIS installer for your Windows user, then open DevMonitor. |
| `DevMonitor_0.3.0_x64-portable.zip` | Extract the entire archive and open `devmonitor.exe`. Keep `WebView2Loader.dll` beside it when included. |

Both packages use the same local data and single-instance lock. Opening DevMonitor again restores the running widget. The portable build does **not** isolate your profiles.

### First connection

1. **Codex** — If needed, install the [official CLI](https://developers.openai.com/codex/cli/) using `npm.cmd install -g @openai/codex` under the standard Windows npm prefix. Choose **+ Account**, name the profile and complete the browser sign-in. **Sign in with Brave** is available for new or unlinked profiles when Brave is detected. Repeat for each independent account.
2. **GitHub** — Open **Settings → GitHub** and set the profile to display. In **Windows Credential Manager → Windows Credentials**, add a generic credential named `DevMonitor/GitHub`. Use your GitHub login and a fine-grained token with public read access in the password field. Choose **Connect** in DevMonitor. Leave private activity off unless needed. Changing an existing target clears its local history after confirmation.
3. **Desktop** — Drag the title bar to move the frameless window. Use the pin for always-on-top and the gear for layout, opacity, monitor selection and startup. Minimize to continue syncing in the tray. Choose **Exit DevMonitor** to stop it.

<details>
<summary><strong>Window settings and click-through recovery</strong></summary>

<p>Click the tray icon or press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>D</kbd> to bring the widget back and disable click-through. The shortcut must be enabled and registered. The tray menu also restores the default width, toggles Ultra and pauses or resumes sync.</p>
<table>
  <tr>
    <td align="center" width="50%"><img src="docs/images/general.png" width="340" alt="General preferences for startup, tray behavior and dashboard sizing"></td>
    <td align="center" width="50%"><img src="docs/images/window-controls.png" width="340" alt="Position settings for monitor selection, edge snapping and click-through recovery"></td>
  </tr>
</table>
</details>

See the [user guide](docs/USER_GUIDE.md) and [authentication guide](docs/AUTHENTICATION.md) before changing an existing connection.

## Performance

The 0.3.0 preview averaged **0.080% CPU, 97.20 MiB private resident and 336.76 MiB summed working sets** in a 130-second run after startup. A second 130-second run after about 17 minutes averaged **0.083% CPU, 91.64 MiB private and 302.42 MiB summed**. The fresh 0.2.0 comparison averaged 0.113%, 90.14 MiB and 298.13 MiB. Cold startup reached **1,160.48 MiB** in 0.3.0 and a second launch reached **1,178.12 MiB**. Staggered reads kept the two cold launches apart. One external CLI still occupied over 1 GiB briefly. See [the updated measurements](docs/PERFORMANCE_REPORT.md) for the later run and limits on comparisons.

In a matched pair of warm runs, **average private resident memory fell 51.5%**, from 149.18 to 72.33 MiB. Version 0.2.0 reuses up to two isolated Codex processes for frequent checks, asks inactive WebView2 instances to reduce memory use and updates only the changed account after a refresh.

| Full process tree | 0.1.1 | 0.2.0 |
| --- | ---: | ---: |
| Average CPU, whole machine | 0.466% | 0.357% |
| Average private resident memory | 149.18 MiB | 72.33 MiB |
| Peak private resident memory during warm monitoring | 1,149.52 MiB | 79.52 MiB |
| Average combined working sets | 521.81 MiB | 276.17 MiB |

Each installed build ran for 130 seconds on the same 16-logical-processor Windows host. The 340 px Detailed dashboard showed two Codex profiles and a 32-week GitHub heatmap. Each run included four scheduled Codex checks between GitHub refreshes. Sampling covered the host, WebView2 and provider descendants at a requested 200 ms interval.

**Earlier cold launch** reached **1,155.10 MiB** of private resident memory in a separate 0.2.0 capture. A cold Codex process alone exceeded 1 GiB. Summed working sets can count shared pages more than once and remain above the 150 MB target. The [performance report](docs/PERFORMANCE_REPORT.md) covers startup, tray operation and measurement limits.

<details>
<summary>Additional 0.2.0 spot check</summary>

A later 130-second sample on the same machine averaged 0.529% CPU, 59.99 MiB private resident memory and 184.97 MiB combined working sets. Peak private resident memory was 73.76 MiB. Window visibility changed during this sample, so it is separate from the matched comparison above.

</details>

## Architecture

```mermaid
flowchart TD
    UI["React widget · Zustand"] <-->|Commands and events| IPC["Tauri IPC"]
    IPC <--> Core["Rust commands and window controls"]
    Core --> Sync["Sync scheduler"]
    Sync --> Adapters["Provider registry"]
    Adapters --> CA["Codex adapter"]
    CA --> Codex["Codex app-server per profile"]
    Adapters --> GH["GitHub adapter"]
    GH --> GitHub["GitHub GraphQL"]
    Codex --> Keyring["OS keyring"]
    GH --> Vault["Windows Credential Manager"]
    Core <--> DB[("SQLite")]
    Sync -->|Validated snapshots| DB
```

| Technology | Responsibility |
| --- | --- |
| Tauri 2, Rust and Tokio | Native window, tray, shortcuts, IPC, scheduling and bounded provider work |
| React 19, TypeScript and Zustand | Typed views, shared state and per-account updates |
| Tailwind CSS, Web Animations and Lucide | Compact layouts, transitions that respect reduced motion, and icons |
| Vite and Vitest | Frontend bundling and automated UI tests |
| SQLite via rusqlite | Local preferences, profile bindings, latest readings and numeric history |

### Security and privacy

- Codex profiles use separate app-owned homes and OS keyring storage. DevMonitor checks the signed-in identity before publishing readings. It leaves Codex Desktop sessions and the Windows default browser alone.
- The GitHub adapter reads only the named Windows credential. No repository write permission is required. Credentials stay outside the React interface.
- Settings and history live under `%LOCALAPPDATA%\app.devmonitor.widget`. Provider refreshes contact the configured services. Database files, exports and backups rely on Windows account permissions and can contain personal information. Keep them out of source control.
- **Settings → About** exports numeric history as JSON. Disconnecting a profile retains its history. Removing it deletes its local records. Existing exports and backups remain separate.

[Architecture notes](docs/ARCHITECTURE.md) · [Database and recovery](docs/DATABASE_SCHEMA.md) · [Security review](docs/SECURITY.md)

## Development

Exit any running DevMonitor instance and open PowerShell on Windows x64 with Git installed. Follow the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for the standard MSVC setup. Install any missing prerequisites with WinGet. The C++ workload includes the Windows SDK when recommended components are selected.

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --id Rustlang.Rustup --exact
winget install --id OpenJS.NodeJS.LTS --exact
winget install --id Microsoft.EdgeWebView2Runtime --exact
```

Reopen PowerShell after installation. Use stable Rust with the MSVC target for this setup. The [build guide](docs/DEVELOPMENT_GUIDE.md) records the GNU toolchain used for the verified 0.2.0 build.

```powershell
git clone https://github.com/Dryn-23/devMonitor.git
Set-Location devMonitor
npm.cmd ci
npm.cmd run tauri dev
```

Tauri starts Vite on port 1420. After closing the development app, run the checks from the repository root.

```powershell
npm.cmd run lint
npm.cmd test
npm.cmd run build
cargo test --locked --release --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml -- --include-ignored
```

The Rust command includes two optional CLI checks in disposable homes. Without the Codex CLI, omit `-- --include-ignored` to skip those two checks.

After the frontend build, compile the native release and package it with the widget closed. The packaging script creates the [Windows installer](https://v2.tauri.app/distribute/windows-installer/) and portable ZIP, and writes `artifacts/SHA256SUMS.txt`.

```powershell
cargo build --locked --release --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml
.\scripts\package.ps1 -BundleOnly
```

<details>
<summary><strong>Repository layout</strong></summary>

```text
assets/                Logo source
docs/                  Guides, reports and screenshots
scripts/               Windows packaging and process-tree measurements
src/                   React dashboard, settings, state and display logic
src-tauri/
  capabilities/        Webview permissions
  icons/               Packaged application icons
  migrations/          SQLite schema
  src/
    providers/         Codex and GitHub adapters
    db.rs              Persistence, backup and export
    main.rs            Tauri commands and application lifecycle
    scheduler.rs       Refresh policy and alerts
    window.rs          Window geometry, tray and shortcuts
tests/                 Frontend regression tests
```

</details>

## Verification and roadmap

**57 tests passed for 0.3.0** — 27 frontend and 30 Rust checks, including the two optional CLI checks. The badge records this release run. Windows testing covered the installer upgrade, application restart, independent account refreshes, GitHub calculations and tray recovery. Network recovery and time jumps were simulated.

- [x] Multi-account Codex monitoring, GitHub contributions and recent reading charts
- [x] Compact layouts, appearance controls and lower memory use during regular monitoring
- [ ] Reduce cold-start memory and measure longer background runs
- [x] Extend card customization and historical analytics with date filters and comparisons
- [ ] Verify physical reboot, sleep and resume, network loss and mixed-DPI displays
- [ ] Evaluate additional providers where eligibility and official interfaces permit
- [ ] Sign Windows packages and prepare a stable release

[Test results](docs/TEST_REPORT.md) · [Release acceptance](docs/FINAL_ACCEPTANCE_REPORT.md) · [Known limitations](docs/KNOWN_LIMITATIONS.md) · [Changelog](CHANGELOG.md)

[Contributing](CONTRIBUTING.md) · [Report a security concern](SECURITY.md)

## Author

DevMonitor is developed by [Dryn-23](https://github.com/Dryn-23). Visit the [project on GitHub](https://github.com/Dryn-23/devMonitor).

## License

This repository does not currently specify an open-source license.
