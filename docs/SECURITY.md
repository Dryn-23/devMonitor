# 0.3.0 security changes

Optional release discovery requests public metadata over HTTPS from api.github.com with redirects disabled, a size limit and no authentication. It parses numeric version tags only. Manual downloads use the fixed repository releases page. No binary is fetched or executed automatically. A checksum detects corruption. Only a trusted signature can identify a publisher. Analytics exports include nicknames and source labels. CSV text is quoted and formula prefixes are escaped. Protect local reports, screenshots and backups.

# Security review

- The release loads bundled local assets. CSP restricts scripts to self, blocks objects and forms, and restricts webview connections to Tauri IPC. Inline styles allow theme and animation properties. The main-window capability permits event subscription and unsubscription only. A separate drag command validates title-bar offsets and reads the actual pointer location. Brave sign-in uses fixed installation candidates and a single verified HTTPS URL passed directly to the browser without a shell. No frontend filesystem, shell, HTTP or remote-origin permissions are granted.
- Rust owns fixed provider URLs and command paths. GitHub requests require HTTPS, use no redirects and read a dedicated Windows credential. The token buffer is zeroized on drop. Normal HTTPS client libraries and the OS may maintain transient memory copies. No passwords or tokens are requested by React.
- Codex uses the managed app-server flow. The browser handles user consent. Profile homes reject reparse points and unexpected local auth/config files. Child environment variables are allowlisted. The app does not read chat transcripts, Markdown prompts, browser storage or Desktop tokens. Provider error bodies and stderr are not forwarded to the UI or logs.
- SQLite uses bound parameters, foreign keys, trusted schema off and secure deletion on. Stored identities, selected private activity, snapshots, exports and backups are personal data. They are ordinary local files protected by the Windows user account. History exports omit identities, names, calendar entries, repository activity and credentials. Anyone with access to the same Windows account may access that user's files and credentials.
- Uninstall removes program files and the normal startup entry. Disconnect first to clear dedicated credentials. Deleting data is separate from revoking provider access. Backups, WAL files and external copies can outlive removal. No forensic erasure guarantee is made.

## Dependency findings

The first scan found [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html) in libsqlite3-sys 0.36.0. The lockfile now uses rusqlite 0.44.0 with libsqlite3-sys 0.41.0. The unmaintained chrono dependency was replaced by time. A second RustSec scan against 1,720 advisories found no known vulnerability among 470 locked crates. Maintenance warnings remain for zbus_names, zvariant and zvariant_derive. Each inverse dependency tree was empty on the Windows target. npm audit reported zero vulnerabilities.

This was an implementation review and dependency check. Live sign-in, malicious local-user scenarios, credential rotation and extended failure recovery need further testing before release. The build is unsigned.
