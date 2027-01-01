# Contributing to DevMonitor

Describe your goal in an issue before making large changes. Use the [development instructions](README.md#development) on Windows x64. Keep account data, captures and build products out of commits. Use fixtures in tests and preserve the validation boundary between Tauri and the page.

Run `npm ci`, `npm run lint`, `npm test`, `npm run build` and the Rust commands in [Windows checks](.github/workflows/windows.yml). Two optional integration tests need the local Codex CLI. They run only in isolated profiles. Avoid signing in during tests. Include the exact checks you ran and separate physical Windows results from simulations.

Licensing remains undecided. Please discuss contributions with the maintainer before submitting code.
