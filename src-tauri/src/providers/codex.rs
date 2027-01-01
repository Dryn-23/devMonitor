use super::*;
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::Manager;

// Retain at most two frequently used, already verified app servers. Each entry
// owns exactly one private stdio stream and UUID home. Taking exclusive ownership
// means cancellation, a timeout or any failed check drops and kills that child.
#[derive(Default)]
pub struct Sessions(Mutex<HashMap<String, (Server, Instant)>>);
impl Sessions {
    pub fn contains(&self, id: &str) -> bool {
        self.0.lock().unwrap().contains_key(id)
    }
    pub fn clear(&self) {
        self.0.lock().unwrap().clear()
    }
    pub fn forget(&self, id: &str) {
        self.0.lock().unwrap().remove(id);
    }
    pub fn expire(&self) {
        self.0.lock().unwrap().retain(|_, (server, t)| {
            t.elapsed() < Duration::from_secs(150) && matches!(server.process.try_wait(), Ok(None))
        });
    }
    fn take(&self, id: &str) -> Option<Server> {
        let (mut server, at) = self.0.lock().unwrap().remove(id)?;
        (at.elapsed() < Duration::from_secs(150) && matches!(server.process.try_wait(), Ok(None)))
            .then_some(server)
    }
    fn put(&self, id: &str, server: Server) {
        let mut idle = self.0.lock().unwrap();
        if idle.len() < 2 {
            idle.insert(id.to_owned(), (server, Instant::now()));
        }
    }
}
fn frequent(s: &Settings) -> bool {
    s.auto && s.interval_for("codex") <= 120
}

use std::{env, fs, os::windows::fs::MetadataExt, path::PathBuf, process::Stdio};
use tauri_plugin_opener::OpenerExt;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    process::{Child, ChildStdout, Command},
};
use uuid::Uuid;

// Do not accept executable paths or command-line switches from the webview.
pub(super) fn brave_path() -> Option<PathBuf> {
    ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(env::var_os)
        .map(|base| PathBuf::from(base).join(r"BraveSoftware\Brave-Browser\Application\brave.exe"))
        .find(|p| p.is_absolute() && p.is_file())
}
fn checked_login_url(url: &str) -> Read<reqwest::Url> {
    let parsed = reqwest::Url::parse(url).map_err(|_| Failure::Auth)?;
    if parsed.scheme() != "https"
        || parsed.host_str() != Some("auth.openai.com")
        || parsed.port().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(Failure::Auth);
    }
    Ok(parsed)
}
fn browser_login_needed(trigger: Trigger, unbound: bool, missing: bool) -> bool {
    trigger.interactive() && (missing || unbound)
}

fn home(dir: &Path, id: &str) -> Read<PathBuf> {
    if Uuid::parse_str(id).is_err() || id.len() != 36 {
        return Err(Failure::Secure);
    }
    let base = dir.join("profiles");
    let path = base.join(id);
    for p in [dir, &base, &path] {
        if !p.exists() {
            fs::create_dir(p).map_err(|_| Failure::Secure)?
        }
        let m = p.symlink_metadata().map_err(|_| Failure::Secure)?;
        if !m.is_dir() || m.file_attributes() & 0x400 != 0 {
            return Err(Failure::Secure);
        }
    }
    for f in ["auth.json", "config.toml"] {
        if path.join(f).symlink_metadata().is_ok() {
            return Err(Failure::Secure);
        }
    }
    Ok(path)
}
fn cli() -> Read<PathBuf> {
    // Never resolve executables from the working directory or execute npm's command wrapper.
    let roaming = env::var_os("APPDATA").ok_or(Failure::MissingCli)?;
    let base = PathBuf::from(roaming).join(r"npm\node_modules\@openai");
    let vendor = r"codex-win32-x64\vendor\x86_64-pc-windows-msvc\bin\codex.exe";
    [
        base.join(r"codex\node_modules\@openai").join(vendor),
        base.join(vendor),
    ]
    .into_iter()
    .find(|p| p.is_absolute() && p.is_file())
    .ok_or(Failure::MissingCli)
}
struct Server {
    process: Child,
    lines: Lines<BufReader<ChildStdout>>,
}
impl Server {
    async fn open(dir: &Path, id: &str) -> Read<Self> {
        let path = home(dir, id)?;
        let mut cmd = Command::new(cli()?);
        cmd.env_clear();
        for k in [
            "SystemRoot",
            "WINDIR",
            "LOCALAPPDATA",
            "APPDATA",
            "USERPROFILE",
            "TEMP",
            "TMP",
            "ProgramData",
            "ProgramFiles",
            "COMSPEC",
            "USERNAME",
            "HOMEDRIVE",
            "HOMEPATH",
        ] {
            if let Some(v) = env::var_os(k) {
                cmd.env(k, v);
            }
        }
        cmd.env("CODEX_HOME", &path)
            .env(
                "PATH",
                PathBuf::from(env::var_os("SystemRoot").ok_or(Failure::Secure)?).join("System32"),
            )
            .current_dir(&path)
            .args([
                "app-server",
                "--stdio",
                "-c",
                "cli_auth_credentials_store=\"keyring\"",
                "-c",
                "analytics.enabled=false",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .creation_flags(0x08000000);
        let mut process = cmd.spawn().map_err(|_| Failure::MissingCli)?;
        let lines = BufReader::new(process.stdout.take().ok_or(Failure::Unavailable)?).lines();
        let mut server = Self { process, lines };
        server.rpc(1,"initialize",json!({"clientInfo":{"name":"devmonitor","title":"DevMonitor","version":env!("CARGO_PKG_VERSION")}})).await?;
        server.send(json!({"method":"initialized"})).await?;
        Ok(server)
    }
    async fn send(&mut self, v: Value) -> Read<()> {
        let line = format!("{v}\n");
        self.process
            .stdin
            .as_mut()
            .ok_or(Failure::Unavailable)?
            .write_all(line.as_bytes())
            .await
            .map_err(|_| Failure::Unavailable)
    }
    async fn next(&mut self) -> Read<Value> {
        let line = self
            .lines
            .next_line()
            .await
            .map_err(|_| Failure::Unavailable)?
            .ok_or(Failure::Unavailable)?;
        serde_json::from_str(&line).map_err(|_| Failure::Invalid)
    }
    async fn rpc(&mut self, id: i64, method: &str, params: Value) -> Read<Value> {
        let mut req = json!({"id":id,"method":method});
        if !params.is_null() {
            req["params"] = params;
        }
        self.send(req).await?;
        loop {
            let mut v = self.next().await?;
            if v["id"] != id {
                continue;
            }
            if !v["error"].is_null() {
                let e = v["error"].to_string().to_ascii_lowercase();
                return Err(
                    if e.contains("401")
                        || e.contains("unauthorized")
                        || e.contains("not logged")
                        || e.contains("expired")
                    {
                        Failure::Auth
                    } else if e.contains("429") || e.contains("overload") {
                        Failure::Limit(120)
                    } else {
                        Failure::Unavailable
                    },
                );
            }
            return v.get_mut("result").map(Value::take).ok_or(Failure::Invalid);
        }
    }
    async fn login(&mut self, app: &AppHandle, trigger: Trigger) -> Read<()> {
        if !trigger.interactive() {
            return Err(Failure::Auth);
        }
        let start = self
            .rpc(3, "account/login/start", json!({"type":"chatgpt"}))
            .await?;
        let url = start["authUrl"].as_str().ok_or(Failure::Auth)?;
        let parsed = checked_login_url(url)?;
        if !start["loginId"].is_string() {
            return Err(Failure::Auth);
        }
        if trigger == Trigger::Brave {
            let exe = brave_path().ok_or(Failure::Browser)?;
            // One URL as one argument, no shell. Never fall back to a different
            // browser after the user picked Brave.
            let mut browser = Command::new(exe)
                .arg(parsed.as_str())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| Failure::Browser)?;
            tauri::async_runtime::spawn(async move {
                let _ = browser.wait().await;
            });
        } else {
            app.opener()
                .open_url(parsed.as_str(), None::<&str>)
                .map_err(|_| Failure::Browser)?;
        }
        loop {
            let v = self.next().await?;
            if v["method"] == "account/login/completed"
                && v["params"]["loginId"] == start["loginId"]
            {
                return if v["params"]["success"] == true {
                    Ok(())
                } else {
                    Err(Failure::Auth)
                };
            }
        }
    }
}
fn identity(account: &Value) -> Read<String> {
    if account["account"]["type"] != "chatgpt" {
        return Err(Failure::Auth);
    }
    let id = account["userId"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(Failure::Identity)?;
    let workspace = account["account"]["workspaceName"].as_str().unwrap_or("");
    Ok(json!([id, workspace]).to_string())
}
pub async fn read(
    app: &AppHandle,
    dir: &Path,
    a: &Account,
    trigger: Trigger,
) -> Read<(String, Snapshot)> {
    let core = app.state::<crate::Core>();
    // Always repeat the safe home check, including when reusing an existing pipe.
    home(dir, &a.id)?;
    let cached = core.sessions.take(&a.id);
    let mut server =
        if let Some(server) = cached.filter(|_| !trigger.interactive() && !a.identity.is_empty()) {
            server
        } else {
            Server::open(dir, &a.id).await?
        };
    let mut acct = server
        .rpc(
            2,
            "account/read",
            json!({"refreshToken":trigger.interactive()&&!a.identity.is_empty()}),
        )
        .await?;
    // A cancelled or duplicate first login can leave a session in the
    // unbound app-owned home. Explicit retries must open the chosen browser.
    if browser_login_needed(trigger, a.identity.is_empty(), acct["account"].is_null()) {
        server.login(app, trigger).await?;
        acct = server
            .rpc(4, "account/read", json!({"refreshToken":false}))
            .await?
    }
    let user = identity(&acct)?;
    if !a.identity.is_empty() && a.identity != user {
        return Err(Failure::Identity);
    }
    let limits = server
        .rpc(5, "account/rateLimits/read", Value::Null)
        .await?;
    let tokens = match server.rpc(6, "account/usage/read", Value::Null).await {
        Ok(v) => v,
        Err(Failure::Unavailable) => Value::Null,
        Err(e) => return Err(e),
    };
    let check = server
        .rpc(7, "account/read", json!({"refreshToken":false}))
        .await?;
    if identity(&check)? != user {
        return Err(Failure::Identity);
    }
    let snapshot = normalize(a, &limits, &tokens)?;
    if !trigger.interactive()
        && a.enabled
        && a.identity == user
        && frequent(&core.settings())
        && !core.slots.is_closed()
    {
        core.sessions.put(&a.id, server);
    }
    Ok((user, snapshot))
}
pub async fn disconnect(dir: &Path, a: &Account) -> Read<()> {
    let mut server = Server::open(dir, &a.id).await?;
    // Only the dedicated UUID home has been selected. No fallback to shared CLI storage.
    server
        .rpc(8, "account/logout", Value::Null)
        .await
        .map(|_| ())
}
fn normalize(a: &Account, limits: &Value, tokens: &Value) -> Read<Snapshot> {
    let mut snap = Snapshot::new(a, "Codex app-server · account");
    let buckets: Vec<(&str, &Value)> = match limits["rateLimitsByLimitId"]
        .as_object()
        .filter(|m| !m.is_empty())
    {
        Some(map) => map.iter().map(|(k, v)| (k.as_str(), v)).collect(),
        None => vec![("Codex", &limits["rateLimits"])],
    };
    for (key, v) in buckets {
        let label = match v["limitName"].as_str() {
            Some(n) if n != key => format!("{n} ({key})"),
            _ => key.to_owned(),
        };
        for (field, fallback) in [("primary", "Primary"), ("secondary", "Secondary")] {
            let w = &v[field];
            if w.is_null() {
                continue;
            }
            let Some(used) = w["usedPercent"].as_u64().filter(|n| *n <= 100) else {
                return Err(Failure::Invalid);
            };
            let period = match w["windowDurationMins"].as_u64() {
                Some(10080) => "Weekly".into(),
                Some(m) if m > 0 && m % 60 == 0 => format!("{}h", m / 60),
                Some(m) if m > 0 => format!("{m}m"),
                _ => fallback.into(),
            };
            snap.metrics.push(Metric {
                kind: "Remaining".into(),
                value: 100 - used,
                unit: "%".into(),
                period,
                reset: w["resetsAt"].as_i64().filter(|n| *n > 0),
                bucket: label.clone(),
            })
        }
    }
    if let Some(n) = tokens["summary"]["lifetimeTokens"]
        .as_u64()
        .filter(|n| *n <= 9007199254740991)
    {
        snap.metrics.push(Metric {
            kind: "Usage".into(),
            value: n,
            unit: "tokens".into(),
            period: "Lifetime".into(),
            reset: None,
            bucket: "Account".into(),
        })
    }
    if snap.metrics.is_empty() {
        return Err(Failure::Unavailable);
    }
    Ok(snap)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interactive_retries_and_browser_boundaries() {
        assert!(browser_login_needed(Trigger::Brave, true, false));
        assert!(browser_login_needed(Trigger::SignIn, false, true));
        assert!(!browser_login_needed(Trigger::Brave, false, false));
        for trigger in [Trigger::Automatic, Trigger::Manual] {
            assert!(!browser_login_needed(trigger, true, true));
        }
        assert!(checked_login_url("https://auth.openai.com/oauth/authorize?test=1").is_ok());
        for address in [
            "http://auth.openai.com",
            "https://auth.openai.com.example.org",
            "https://other@auth.openai.com",
            "https://auth.openai.com:4000",
            "file:///C:/",
        ] {
            assert!(checked_login_url(address).is_err());
        }
    }
    #[test]
    fn binds_stable_identity_without_email() {
        let one = json!({"userId":"user-one","account":{"type":"chatgpt","email":"never-export","workspaceName":"A"}});
        let two = json!({"userId":"user-two","account":{"type":"chatgpt","workspaceName":"A"}});
        assert_ne!(identity(&one).unwrap(), identity(&two).unwrap());
        assert!(!identity(&one).unwrap().contains("never-export"));
        assert!(identity(&json!({"account":{"type":"chatgpt"}})).is_err());
    }
    #[test]
    fn independent_windows() {
        let a = Account::new("codex", "A");
        let l = json!({"rateLimitsByLimitId":{"X":{"primary":{"usedPercent":100,"resetsAt":71},"secondary":{"usedPercent":35,"windowDurationMins":10080}},"Y":{"primary":{"usedPercent":5,"windowDurationMins":300}}}});
        let s = normalize(&a, &l, &Value::Null).unwrap();
        assert_eq!(s.metrics.len(), 3);
        assert_eq!(s.metrics[0].value, 0);
        assert_eq!(s.metrics[0].reset, Some(71));
        assert_eq!(s.metrics[1].period, "Weekly");
        assert_eq!(s.metrics[2].value, 95);
        assert!(normalize(&a, &Value::Null, &Value::Null).is_err());
        assert!(
            normalize(
                &a,
                &json!({"rateLimits":{"primary":{"usedPercent":112}}}),
                &Value::Null
            )
            .is_err()
        );
        assert!(matches!(
            identity(&json!({"account":null})),
            Err(Failure::Auth)
        ));
    }
    #[test]
    fn background_reuse_requires_short_automatic_intervals() {
        let mut s = Settings::default();
        assert!(frequent(&s));
        s.overrides.insert("codex".into(), 121);
        assert!(!frequent(&s));
        s.overrides.clear();
        s.auto = false;
        assert!(!frequent(&s));
    }
    #[tokio::test]
    #[ignore = "installed CLI with disposable UUID homes"]
    async fn idle_server_can_only_be_taken_once_and_by_its_own_profile() {
        let dir = env::temp_dir().join(Uuid::new_v4().to_string());
        let a = Uuid::new_v4().to_string();
        let b = Uuid::new_v4().to_string();
        let pool = Sessions::default();
        let server = Server::open(&dir, &a).await.unwrap();
        let pid = server.process.id();
        pool.put(&a, server);
        assert!(pool.take(&b).is_none());
        let mut again = pool.take(&a).unwrap();
        assert_eq!(again.process.id(), pid);
        assert!(pool.take(&a).is_none());
        for _ in 0..2 {
            let r = again
                .rpc(2, "account/read", json!({"refreshToken":false}))
                .await
                .unwrap();
            assert!(r["account"].is_null());
        }
        pool.put(&a, again);
        pool.forget(&a);
        assert!(pool.take(&a).is_none());
    }
    #[tokio::test]
    #[ignore = "requires installed Codex CLI, fresh disposable home only"]
    async fn unsigned_handshake() {
        let root = env::temp_dir().join(Uuid::new_v4().to_string());
        let id = Uuid::new_v4().to_string();
        assert_ne!(
            home(&root, &id).unwrap(),
            home(&root, &Uuid::new_v4().to_string()).unwrap()
        );
        assert!(home(&root, "../").is_err());
        let mut server = Server::open(&root, &id).await.unwrap();
        let v = server
            .rpc(2, "account/read", json!({"refreshToken":false}))
            .await
            .unwrap();
        assert!(v["account"].is_null())
    }
}
