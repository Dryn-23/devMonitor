# Build and verification

Use Windows x64, Git, Node.js with npm, WebView2 and a stable Rust toolchain. The conventional setup uses [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/) and Visual Studio C++ build tools. This machine had Node 26.11.1, npm 11.20.0, Git 2.56.0, WebView2 159.0.4402.78 and no usable Visual Studio C++ workload or Rust on PATH.

The tested toolchain used Rust 1.101.0 x86_64-pc-windows-gnu with w64devkit 2.12.1. It is local to the build workspace under .tooling. No system PATH changes are required. GCC 16.2 in this distribution includes the exception symbols in libgcc.a. The local compiler setup supplies that archive under the libgcc_eh.a name Rust expects. LLVM MinGW alone lacked the two required GCC archives. Neither toolchain is included in the distributable.

## Reproduce from source

In PowerShell, start in the source root. With the normal system Rust toolchain, skip the first line. To reuse the installed portable compiler on this host, use the first line as shown.

```powershell
. C:\Code\Software\DevMonitor\scripts\env.ps1
npm.cmd ci
npm.cmd run lint
npm.cmd test
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --release --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --release --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri dev
```

The optional CLI test uses a new temporary home, makes an unauthenticated account read and never starts login. Append `-- --include-ignored` to the cargo test command when the configured Codex npm binary exists. Run npm audit and cargo audit against src-tauri/Cargo.lock as separate release checks. The RustSec scanner is an external development tool.

## Distribution

Close DevMonitor before building. Windows locks the loaded executable and WebView2Loader.dll. Run `./scripts/package.ps1` to produce the NSIS installer and portable archive in artifacts. The checked package used a separate locked cargo release build with the tauri/custom-protocol feature after npm run build, followed by `./scripts/package.ps1 -BundleOnly`. Both paths require the matching Rust target and bundler dependencies. To regenerate the icon, run `npm.cmd run tauri icon -- assets/icon.svg --output .tooling/icons` and copy icon.ico and icon.png to src-tauri/icons.

The NSIS package is a per-user install. The [Windows installer guide](https://v2.tauri.app/distribute/windows-installer/) describes bundler options. There is no signing certificate, auto-updater, cloud deployment or remote Git push. Do not publish builds from this workspace without review.

Use `./scripts/measure.ps1` with a single running instance to record the process tree. The script measures Windows memory and CPU counters. It records no process command lines or tokens.
