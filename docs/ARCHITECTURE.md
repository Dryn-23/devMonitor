# Architecture

DevMonitor is a single-instance Tauri 2 process with a local React webview. Rust owns credentials, external I/O, identities, SQLite, scheduling and window policy. There is no remote server to deploy.

## Data flow

1. The webview calls `read_view` to populate Zustand. The registry supplies availability, methods, metric types, refresh minima and limitations. Setup tiles have no snapshots. `perform` accepts a fixed collection of actions, validates arguments and performs the native operation. `fit` can change only the main window height. `history` returns the latest 96 numeric samples for one existing account.
2. The scheduler takes a copy of the profile, marks it synchronizing and releases the database lock before provider I/O. There are three permits, a per-account job map, and a single interactive Codex sign-in lock. Each job returns either an identity and normalized snapshot or a closed error category. The UI receives an event and reloads local state.
3. Provider reads validate identity before publishing and compare against existing profile bindings. Rust persists account state, the current snapshot and numeric history together. Offline and error paths retain the last success with a visible freshness label. Restarted readings start cached. Local timers derive countdowns and UI age without polling HTTP.
4. A tray menu, keyboard shortcut and native window events share the same preferences. Title-bar dragging uses captured pointer offsets and native cursor coordinates. The webview requests content height via a debounced ResizeObserver. Sizing uses the client rectangle and clamps to monitor work areas. Position and dimensions save after movement settles. Tray exit aborts active jobs. Codex child processes use kill-on-drop.

## Extending providers

`src-tauri/src/providers/mod.rs` is the adapter registry. Each adapter describes its capabilities and handles sign-in or refresh, validation, retrieval and disconnection. The Rust data model in `model.rs` and TypeScript definitions in `src/model.ts` use the same serialized shape. They are maintained together by hand. Tests exercise real Rust serialization and UI consumption separately. The UI never receives provider credentials or internal identity bindings.

For a new provider add a registry entry, typed normalization, identity checks, a supported authorization method and negative tests. Unknown readings are omitted. A new unit or connection mechanism may require an additional renderer or native action. No integrations beyond the initial list are bundled.

## Trade-offs

Only numeric history is retained for charts and export. The latest calendar and activity are cached as a single document to keep per-refresh writes small. The Codex adapter creates an isolated short-lived server per read. Browser sign-in is explicitly triggered and supports either the default browser or an installed Brave executable. This limits continuous CLI residency. Short-lived process peaks complicate CPU sampling. See the performance report. Window resizing and always-on-top use Tauri. Opacity and read-only credential access use narrowly scoped Windows APIs.
