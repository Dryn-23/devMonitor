#![recursion_limit = "512"]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod analytics;
mod db;
mod model;
mod providers;
mod scheduler;
mod updates;
mod window;
use db::Db;
use model::*;
use providers::{Provider, Trigger};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Semaphore;
struct Core {
    isolated: bool,
    dir: PathBuf,
    db: Mutex<Db>,
    jobs: Mutex<HashMap<String, tauri::async_runtime::JoinHandle<()>>>,
    slots: Semaphore,
    sessions: providers::Sessions,
    reads: tokio::sync::Mutex<()>,
    wake: tokio::sync::Notify,
    login: tokio::sync::Mutex<()>,
    shortcut: AtomicBool,
    hidden: AtomicBool,
    through: AtomicBool,
    moved: AtomicU64,
}
impl Core {
    fn settings(&self) -> Settings {
        self.db.lock().unwrap().settings.clone()
    }
}
fn changed(app: &AppHandle) {
    let _ = app.emit("changed", ());
}
#[tauri::command]
fn read_view(app: AppHandle) -> Value {
    let c = app.state::<Core>();
    let monitors = window::monitors(&window::main_window(&app));
    let d = c.db.lock().unwrap();
    json!({"isolated":c.isolated,"settings":d.settings,"accounts":d.accounts.iter().map(Account::view).collect::<Vec<_>>(),"providers":providers::registry(),"monitors":monitors,"location":c.dir,"version":env!("CARGO_PKG_VERSION"),"shortcutReady":c.shortcut.load(Ordering::Relaxed),"through":c.through.load(Ordering::Relaxed),"brave":providers::has_brave()})
}
#[tauri::command]
fn notices(app: AppHandle) -> Result<Vec<(i64, String, String)>> {
    app.state::<Core>().db.lock().unwrap().notices()
}
#[tauri::command]
fn history(app: AppHandle, id: String) -> Result<Vec<Snapshot>> {
    app.state::<Core>().db.lock().unwrap().history(&id)
}
fn settings(app: &AppHandle, p: Value) -> Result<()> {
    let c = app.state::<Core>();
    let old = c.settings();
    let s = old.patched(p)?;
    if c.isolated && (s.startup || s.check_releases) {
        return Err(INVALID);
    }
    if s == old {
        return Ok(());
    }
    if s.monitor != old.monitor
        && s.monitor != "Primary"
        && !window::monitors(&window::main_window(app)).contains(&s.monitor)
    {
        return Err(INVALID);
    }
    let retarget = s.username != old.username;
    let privacy = s.private_activity != old.private_activity;
    window::apply(app, &s, Some(&old))?;
    let mut db = c.db.lock().unwrap();
    if (retarget || privacy)
        && db
            .accounts
            .iter()
            .any(|a| a.provider == "github" && a.status == "Synchronizing")
    {
        return Err("Wait for the GitHub refresh to finish.");
    }
    let previous = db.accounts.clone();
    if retarget {
        db.accounts.retain(|a| a.provider != "github")
    }
    for a in &mut db.accounts {
        if a.provider == "github" && privacy {
            if let Some(last) = &mut a.last {
                last.activity.retain(|item| !item.private)
            }
            a.next = 0
        }
        if a.failures == 0 && (old.interval_for(&a.provider) != s.interval_for(&a.provider)) {
            a.next = a
                .last
                .as_ref()
                .map_or(0, |r| r.retrieved + s.interval_for(&a.provider))
        }
    }
    db.settings = s.clone();
    if db.persist(None).is_err() {
        db.settings = old.clone();
        db.accounts = previous;
        drop(db);
        let _ = window::apply(app, &old, Some(&s));
        return Err(DB);
    }
    if !s.auto || s.interval_for("codex") > 120 {
        c.sessions.clear();
    }
    c.wake.notify_one();
    Ok(())
}
fn edit_profile(db: &mut Db, p: Value) -> Result<()> {
    let id = p["id"].as_str().ok_or(INVALID)?;
    if let Some(n) = p["name"].as_str() {
        let n = nickname(n)?;
        if db
            .accounts
            .iter()
            .any(|a| a.id != id && a.name.eq_ignore_ascii_case(&n))
        {
            return Err("Nickname already in use.");
        }
        db.edit(id)?.name = n
    }
    let a = db.edit(id)?;
    if let Some(b) = p["pinned"].as_bool() {
        a.pinned = b
    }
    if let Some(b) = p["hidden"].as_bool() {
        a.hidden = b
    }
    if let Some(b) = p["collapsed"].as_bool() {
        a.collapsed = b
    }
    db.persist(None)
}
fn add(db: &mut Db, provider: &str, name: &str) -> Result<String> {
    let n = nickname(name)?;
    if Provider::get(provider)?.capability()["method"].is_null() || db.accounts.len() >= 32 {
        return Err(INVALID);
    }
    if db
        .accounts
        .iter()
        .any(|a| a.provider == provider && a.name.eq_ignore_ascii_case(&n))
    {
        return Err("Profile already exists.");
    }
    let a = Account::new(provider, &n);
    let id = a.id.clone();
    db.accounts.push(a);
    if db.persist(None).is_err() {
        db.accounts.pop();
        return Err(DB);
    }
    Ok(id)
}
async fn disconnect(app: &AppHandle, id: &str, remove: bool) -> Result<()> {
    let c = app.state::<Core>();
    let a = {
        let mut d = c.db.lock().unwrap();
        let a = d.edit(id)?;
        if a.status == "Synchronizing" {
            return Err("Wait for sign-in or sync to finish.");
        }
        let previous = a.clone();
        a.status = "Synchronizing".into();
        a.enabled = false;
        previous
    };
    c.sessions.forget(id);
    let result = if a.provider == "codex"
        && a.identity.is_empty()
        && a.message.contains("CLI was not found")
    {
        Ok(Ok(()))
    } else {
        tokio::time::timeout(
            Duration::from_secs(15),
            Provider::get(&a.provider)?.disconnect(&c.dir, &a),
        )
        .await
    };
    let mut d = c.db.lock().unwrap();
    if !matches!(result, Ok(Ok(()))) {
        *d.edit(id)? = a;
        return Err("Credential cleanup failed. Profile retained.");
    }
    if remove {
        d.settings.cards.remove(id);
        d.settings.rules.remove(id);
        d.accounts.retain(|a| a.id != id)
    } else {
        let a = d.edit(id)?;
        a.status = AUTH.into();
        a.message = "Disconnected.".into();
        a.next = 0;
        if let Some(s) = &mut a.last {
            s.freshness = "Cached".into()
        }
    }
    d.persist(None)
}
#[tauri::command]
async fn perform(app: AppHandle, action: String, payload: Value) -> Result<String> {
    let c = app.state::<Core>();
    let w = window::main_window(&app);
    let id = || payload.as_str().ok_or(INVALID);
    if c.isolated
        && matches!(
            action.as_str(),
            "connect"
                | "add"
                | "addBrave"
                | "connectBrave"
                | "disconnect"
                | "remove"
                | "credentials"
                | "refresh"
                | "restore"
                | "checkReleases"
        )
    {
        return Err("Unavailable in isolated preview.");
    }
    match action.as_str() {
        "exit" => app.exit(0),
        "resetWindow" => window::reset(&w, &c.settings()),
        "hide" => window::hide(&app)?,
        "close" => {
            if c.settings().tray {
                window::hide(&app)?
            } else {
                app.exit(0)
            }
        }
        "through" => window::through(&app)?,
        "settings" => settings(&app, payload)?,
        "profile" => edit_profile(&mut c.db.lock().unwrap(), payload)?,
        "testNotice" => scheduler::notify(&app, None, "Test", "Test notification from DevMonitor")?,
        "resetLayout" => c.db.lock().unwrap().reset_layout()?,
        "order" => {
            let ids: Vec<String> = serde_json::from_value(payload).map_err(|_| INVALID)?;
            let mut db = c.db.lock().unwrap();
            if ids.len() != db.accounts.len() || !db.accounts.iter().all(|a| ids.contains(&a.id)) {
                return Err(INVALID);
            }
            db.accounts
                .sort_by_key(|a| ids.iter().position(|id| id == &a.id));
            db.persist(None)?
        }
        "add" | "addBrave" => {
            let p = payload["provider"].as_str().ok_or(INVALID)?;
            if p == "github" {
                return Err(INVALID);
            }
            let id = add(
                &mut c.db.lock().unwrap(),
                p,
                payload["name"].as_str().ok_or(INVALID)?,
            )?;
            scheduler::schedule(
                &app,
                Some(&id),
                if action == "addBrave" {
                    Trigger::Brave
                } else {
                    Trigger::SignIn
                },
            )?
        }
        "connect" => {
            let id = if id()? == "github" {
                let mut db = c.db.lock().unwrap();
                let login = db.settings.username.clone();
                if let Some(a) = db.accounts.iter().find(|a| a.provider == "github") {
                    a.id.clone()
                } else {
                    add(&mut db, "github", &login)?
                }
            } else {
                id()?.to_string()
            };
            scheduler::schedule(&app, Some(&id), Trigger::SignIn)?
        }
        "connectBrave" => scheduler::schedule(&app, Some(id()?), Trigger::Brave)?,
        "disconnect" | "remove" => disconnect(&app, id()?, action == "remove").await?,
        "refresh" => scheduler::schedule(&app, payload.as_str(), Trigger::Manual)?,
        "checkReleases" => {
            return Ok(updates::check()
                .await?
                .unwrap_or_else(|| "No newer numbered GitHub release found.".into()));
        }
        "releases" => app
            .opener()
            .open_url(
                "https://github.com/Dryn-23/devMonitor/releases",
                None::<&str>,
            )
            .map_err(|_| INVALID)?,
        "openGithub" => app
            .opener()
            .open_url(
                format!("https://github.com/{}", c.settings().username),
                None::<&str>,
            )
            .map_err(|_| INVALID)?,
        "credentials" => {
            use std::os::windows::process::CommandExt;
            let path = PathBuf::from(std::env::var_os("SystemRoot").ok_or(INVALID)?)
                .join(r"System32\control.exe");
            std::process::Command::new(path)
                .args(["/name", "Microsoft.CredentialManager"])
                .creation_flags(0x08000000)
                .spawn()
                .map_err(|_| INVALID)?;
        }
        "docs" => {
            let path = c.dir.join("User guide.txt");
            std::fs::write(&path, include_str!("../../docs/USER_GUIDE.md")).map_err(|_| DB)?;
            app.opener()
                .open_path(path.display().to_string(), None::<&str>)
                .map_err(|_| INVALID)?;
        }
        "export" => return c.db.lock().unwrap().export(&c.dir),
        "backup" => {
            let db = c.db.lock().unwrap();
            db.persist(None)?;
            db.backup(&c.dir)?;
            return Ok("Verified backup saved in the data folder.".into());
        }
        "restore" => {
            let old = c.settings();
            c.db.lock().unwrap().restore(&c.dir)?;
            c.sessions.clear();
            c.wake.notify_one();
            window::apply(&app, &c.settings(), Some(&old))?;
        }
        _ => return Err(INVALID),
    }
    if !matches!(
        action.as_str(),
        "checkReleases"
            | "releases"
            | "refresh"
            | "openGithub"
            | "docs"
            | "credentials"
            | "exit"
            | "hide"
            | "close"
            | "resetWindow"
    ) {
        changed(&app);
    }
    Ok(String::new())
}
fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::recover(app)
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let exe = std::env::current_exe()?;
            let isolated = exe.with_file_name("devmonitor.preview").is_file();
            let dir = if isolated {
                std::env::temp_dir().join(format!("DevMonitor-preview-{}", uuid::Uuid::new_v4()))
            } else {
                app.path().app_local_data_dir()?
            };
            std::fs::create_dir_all(&dir)?;
            let mut db = Db::open(&dir).map_err(std::io::Error::other)?;
            db.settings.startup = !isolated && window::startup_enabled();
            app.manage(Core {
                isolated,
                hidden: AtomicBool::new(db.settings.minimized),
                dir,
                db: Mutex::new(db),
                jobs: Mutex::new(HashMap::new()),
                slots: Semaphore::new(3),
                sessions: providers::Sessions::default(),
                reads: tokio::sync::Mutex::new(()),
                wake: tokio::sync::Notify::new(),
                login: tokio::sync::Mutex::new(()),
                shortcut: AtomicBool::new(false),
                through: AtomicBool::new(false),
                moved: AtomicU64::new(0),
            });
            window::setup(app.handle())?;
            if !isolated {
                scheduler::start(app.handle().clone());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            perform,
            read_view,
            history,
            notices,
            analytics::readings,
            analytics::export_readings,
            window::fit,
            window::webview_idle,
            window::drag_widget
        ])
        .on_window_event(|w, event| {
            let Some(c) = w.try_state::<Core>() else {
                return;
            };
            match event {
                WindowEvent::CloseRequested { api, .. } if c.settings().tray => {
                    api.prevent_close();
                    let _ = window::hide(w.app_handle());
                }
                WindowEvent::Resized(_)
                | WindowEvent::Moved(_)
                | WindowEvent::ScaleFactorChanged { .. } => {
                    let n = c.moved.fetch_add(1, Ordering::Relaxed) + 1;
                    let app = w.app_handle().clone();
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(420)).await;
                        if app.state::<Core>().moved.load(Ordering::Relaxed) == n
                            && app.get_webview_window("main").is_some()
                        {
                            window::settle(&app)
                        }
                    });
                }
                _ => (),
            }
        })
        .build(tauri::generate_context!())
        .expect("Desktop startup failed");
    app.run(|app, event| {
        if let RunEvent::Exit = event {
            let c = app.state::<Core>();
            c.slots.close();
            c.sessions.clear();
            for (_, j) in c.jobs.lock().unwrap().drain() {
                j.abort()
            }
        }
    });
}
#[test]
fn blocked_profiles_are_never_created() {
    let path = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&path).unwrap();
    let mut db = Db::open(&path).unwrap();
    for id in ["claude", "claudeCode", "google"] {
        assert!(add(&mut db, id, "Example").is_err())
    }
    assert!(db.accounts.is_empty());
    drop(db);
    std::fs::remove_dir_all(path).unwrap()
}
