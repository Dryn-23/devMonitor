# Database and recovery

The database is `%LOCALAPPDATA%\app.devmonitor.widget\monitor.sqlite`. Rust opens it in WAL mode and enables foreign keys, secure delete and trusted schema restrictions. Migration 001 runs transactionally on a fresh database and sets user_version to 1. Unknown versions are rejected.

| Table | Stored data |
| --- | --- |
| settings | Singleton JSON object with validated preferences, including sync and notification choices |
| bounds | Saved physical position and client dimensions |
| accounts | Random local ID, priority, profile metadata, identity binding, status, retry time and latest cached snapshot |
| history | Account ID, UTC epoch seconds and numeric snapshot JSON, keyed by account and time. Account deletion cascades. A timestamp index supports pruning. |

The snapshot envelope stores provider, local account ID, source, quality, retrieval time and freshness. Each metric identifies bucket, kind, value, unit, period and optional reset timestamp. No conversion between quotas, tokens and contributions occurs. Data retention runs on persistence and defaults to 30 days. The latest reading remains a separate cache.

About → Backup uses SQLite online backup and checks integrity before replacing backup.sqlite. Restore checks integrity, validates preferences and loads matching profile history in one transaction. Current authorization bindings, target, startup and private activity permissions are preserved. Restoring does not resurrect deleted profiles or replace newer current readings. If startup itself fails, exit, preserve the data directory and its WAL siblings, and use a trusted verified backup in a separate directory before recovery. In-app restore requires a working database.

JSON exports stream numeric records to a new timestamped file in the data directory. No API credentials, provider account identifiers, conversation text or repository names are exported. Older exports and backup files are outside automatic history retention.

## 0.3 additions

The version 1 history and account tables remain intact. Startup creates placement and notices if absent, after rejecting unknown schema versions. Placement stores monitor-relative logical offsets. Notices stores optional account references, local request time in Unix seconds and a short event type with cascading removal. New settings overlay defaults when older JSON is loaded. Use the pre-upgrade SQLite backup when reverting to older binaries because old readers reject unfamiliar settings keys.
