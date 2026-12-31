# Implementation checkpoints

1. Inspect the host, check first-party sources and CLI schemas, classify unavailable connections. Only the approved app-owned profiles can be touched.
2. Build and launch a minimal Tauri shell with a locked Rust and npm dependency graph. Use a portable Windows GNU toolchain for this host without the Visual Studio workload.
3. Verify compact UI, accessibility, settings, card states and calendar against isolated test inputs.
4. Wire native tray, positioning, recovery, shortcuts and startup.
5. Implement the provider contract and privacy boundary. Test Codex stdio protocol with a fresh home. Leave ineligible providers unavailable. Test GitHub calendar and throttling with known responses. Live acceptance requires account owners.
6. Test SQLite history, backup and retention. Exercise retry, cancellation and notification logic.
7. Audit dependencies and permissions. Measure the actual host process tree. Package per-user NSIS, smoke test and record gaps separately from passes.

Source destination is C:\Code\desktop\DevMonitor. Builds are staged in the initially empty C:\Code\Software\DevMonitor workspace. No deployment or remote push.
