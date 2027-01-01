use crate::{
    Core,
    model::*,
    providers::{Failure, Provider, Read, Trigger},
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use tokio::time::{Duration, timeout};
use windows_sys::Win32::Networking::WinInet::InternetGetConnectedState;

fn offline() -> bool {
    let mut flags = 0;
    unsafe { InternetGetConnectedState(&mut flags, 0) == 0 }
}
fn backoff(failures: u32, err: Failure) -> i64 {
    let base = (30_i64 << failures.min(7)).min(3600);
    match err {
        Failure::Limit(d) => base.max(d),
        Failure::Offline => 30,
        _ => base,
    }
}
fn alert(s: &Settings, a: &mut Account, kind: &str) -> bool {
    let ts = now();
    if !s.alerts.iter().any(|k| k == kind) || ts - a.notified.get(kind).copied().unwrap_or(0) < 900
    {
        return false;
    }
    a.notified.insert(kind.into(), ts);
    true
}
fn event(a: &Account, s: &Settings, snap: &Snapshot) -> Option<&'static str> {
    let mut reset = false;
    let mut low = false;
    for m in snap.metrics.iter().filter(|m| m.unit == "%") {
        let old = a.last.as_ref().and_then(|last| {
            last.metrics
                .iter()
                .find(|x| x.unit == m.unit && x.bucket == m.bucket && x.period == m.period)
        });
        let crossed = |v: u8| m.value < u64::from(v) && old.is_none_or(|o| o.value >= u64::from(v));
        if crossed(s.critical) {
            return Some("Critical");
        }
        low |= crossed(s.low);
        reset |=
            old.is_some_and(|o| o.reset.is_some_and(|r| r <= snap.retrieved) && m.reset > o.reset);
    }
    if low {
        Some("Low")
    } else if reset {
        Some("Reset")
    } else {
        None
    }
}
async fn timed<T>(duration: Duration, f: impl std::future::Future<Output = Read<T>>) -> Read<T> {
    timeout(duration, f).await.unwrap_or(Err(Failure::Timeout))
}
pub fn refresh(app: &AppHandle) {
    let _ = schedule(app, None, Trigger::Manual);
}
pub fn schedule(app: &AppHandle, target: Option<&str>, trigger: Trigger) -> Result<()> {
    let authorize = trigger.interactive();
    let auto = trigger == Trigger::Automatic;
    if authorize && target.is_none() {
        return Err(INVALID);
    }
    let core = app.state::<Core>();
    let mut jobs = core.jobs.lock().unwrap();
    let mut db = core.db.lock().unwrap();
    let s = db.settings.clone();
    if auto && !s.auto {
        return Ok(());
    }
    let mut started = Vec::new();
    for account in &mut db.accounts {
        if target.is_some_and(|x| x != account.id) || !authorize && !account.enabled {
            continue;
        }
        if jobs.contains_key(&account.id) || matches!(account.status.as_str(), "Synchronizing") {
            if target.is_some() {
                return Err("Sync already running.");
            }
            continue;
        }
        if auto && account.next > now() {
            continue;
        }
        if !auto
            && account.next > now()
            && (account.failures > 0 && account.status != AUTH
                || account
                    .last
                    .as_ref()
                    .is_some_and(|l| now() - l.retrieved < 15))
            && !authorize
        {
            if target.is_some() {
                return Err("Refresh is cooling down. Try again later.");
            }
            continue;
        }
        if authorize
            && account.failures > 0
            && account.next > now()
            && account.message.contains("throttled")
        {
            return Err("Provider cooldown still active.");
        }
        let provider = Provider::get(&account.provider)?;
        if trigger == Trigger::Brave
            && (account.provider != "codex" || !account.identity.is_empty())
        {
            return Err("Use a new or unlinked Codex profile for Brave.");
        }
        let a = account.job();
        account.status = "Synchronizing".into();
        account.message = String::new();
        if let Some(snap) = &mut account.last {
            snap.freshness = "Cached".into()
        }
        let h = app.clone();
        let config = s.clone();
        let handle = tauri::async_runtime::spawn(async move {
            let c = h.state::<Core>();
            // Serialize ordinary CLI reads before taking a shared slot. Login
            // and GitHub remain independent of the queue and of its timeouts.
            let _reader = if !authorize && a.provider == "codex" {
                Some(c.reads.lock().await)
            } else {
                None
            };
            let Ok(_permit) = c.slots.acquire().await else {
                return;
            };
            let _browser = if authorize && a.provider == "codex" {
                Some(c.login.lock().await)
            } else {
                None
            };
            let outcome = if config.pause_offline && offline() {
                Err(Failure::Offline)
            } else {
                let seconds = if authorize && a.provider == "codex" {
                    180
                } else {
                    25
                };
                timed(
                    Duration::from_secs(seconds),
                    provider.read(&h, &c.dir, &a, &config, trigger),
                )
                .await
            };
            finish(&h, &a, authorize, outcome)
        });
        jobs.insert(account.id.clone(), handle);
        started.push(account.id.clone());
    }
    drop(db);
    if !started.is_empty() {
        // Hold the jobs lock through dispatch so fast completions can't overtake it.
        let _ = app.emit("sync-start", started);
    }
    drop(jobs);
    Ok(())
}
fn finish(app: &AppHandle, prior: &Account, authorize: bool, outcome: Read<(String, Snapshot)>) {
    let core = app.state::<Core>();
    let mut jobs = core.jobs.lock().unwrap();
    if jobs.remove(&prior.id).is_none() {
        return;
    }
    let mut db = core.db.lock().unwrap();
    let s = db.settings.clone();
    let outcome = outcome.and_then(|(identity, snap)| {
        if db
            .accounts
            .iter()
            .any(|b| b.id != prior.id && b.provider == prior.provider && b.identity == identity)
        {
            Err(Failure::Duplicate)
        } else {
            Ok((identity, snap))
        }
    });
    let Ok(a) = db.edit(&prior.id) else { return };
    let success = outcome.is_ok();
    let kind = apply_result(a, prior.enabled, authorize, outcome, &s);
    let notice = kind.filter(|k| alert(&s, a, k));
    if db.sync_result(&prior.id, success).is_err()
        && let Ok(a) = db.edit(&prior.id)
    {
        a.status = "Error".into();
        a.message = DB.into()
    }
    let view = db.account(&prior.id).map(Account::view);
    drop(db);
    if let Ok(v) = view {
        let _ = app.emit("sync-done", v);
    }
    drop(jobs);
    core.wake.notify_one();
    if let Some(kind) = notice {
        let message = match kind {
            "Critical" => "Critical remaining allowance",
            "Low" => "Low remaining allowance",
            "Reset" => "Allowance window reset",
            "Authorization" => "Reconnect an account",
            _ => "Account refresh failed",
        };
        let _ = app
            .notification()
            .builder()
            .title("DevMonitor")
            .body(message)
            .show();
    }
}
fn apply_result(
    a: &mut Account,
    was_enabled: bool,
    authorize: bool,
    outcome: Read<(String, Snapshot)>,
    s: &Settings,
) -> Option<&'static str> {
    match outcome {
        Ok((identity, snap)) => {
            let kind = event(a, s, &snap);
            a.status = "Connected".into();
            a.message.clear();
            a.enabled = true;
            a.identity = identity;
            a.next = now() + s.interval_for(&a.provider);
            a.failures = 0;
            a.last = Some(snap);
            kind
        }
        Err(err) => {
            let (state, msg) = err.public();
            a.status = state.into();
            a.message = msg.into();
            a.enabled = state != AUTH
                && (was_enabled
                    || authorize
                        && !matches!(
                            err,
                            Failure::MissingCli
                                | Failure::Secure
                                | Failure::Timeout
                                | Failure::Browser
                        ));
            a.failures = a.failures.saturating_add(1);
            a.next = now().saturating_add(backoff(a.failures, err));
            if let Some(last) = &mut a.last {
                last.freshness = "Stale".into()
            }
            Some(if state == AUTH {
                "Authorization"
            } else {
                "Failure"
            })
        }
    }
}
// Wall-clock deadlines handle sleep and clock jumps. Bound the monotonic
// sleep as well so we re-check after Windows resumes even without an event.
fn next_due(auto: bool, accounts: &[Account], at: i64) -> u64 {
    if !auto {
        return 15;
    }
    accounts
        .iter()
        .filter(|a| a.enabled && a.status != "Synchronizing")
        .map(|a| a.next.saturating_sub(at).clamp(0, 15) as u64)
        .min()
        .unwrap_or(15)
}
pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut last = std::time::Instant::now();
        while let Some(c) = app.try_state::<Core>() {
            if c.slots.is_closed() {
                break;
            }
            let delay = {
                let db = c.db.lock().unwrap();
                next_due(db.settings.auto, &db.accounts, now())
            };
            if delay == 0 {
                let _ = schedule(&app, None, Trigger::Automatic);
            }
            c.sessions.expire();
            if last.elapsed() >= Duration::from_secs(60) {
                last = std::time::Instant::now();
                if crate::window::main_window(&app)
                    .is_visible()
                    .unwrap_or(false)
                {
                    crate::window::settle(&app)
                }
            }
            tokio::select! {
                _=c.wake.notified()=>{},
                _=tokio::time::sleep(Duration::from_secs(delay.max(1)))=>{}
            }
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deadline_after_sleep_skips_disabled_and_running_jobs() {
        let mut a = Account::new("codex", "a");
        assert_eq!(next_due(true, std::slice::from_ref(&a), 200), 15);
        a.enabled = true;
        a.next = 210;
        assert_eq!(next_due(true, std::slice::from_ref(&a), 200), 10);
        assert_eq!(next_due(true, std::slice::from_ref(&a), 3600), 0);
        assert_eq!(next_due(false, std::slice::from_ref(&a), 3600), 15);
        a.status = "Synchronizing".into();
        assert_eq!(next_due(true, &[a], 3600), 15);
    }
    #[test]
    fn offline_then_recovery_preserves_profile_and_stops_on_auth_loss() {
        let s = Settings::default();
        let mut a = Account::new("codex", "A");
        a.identity = "one".into();
        a.last = Some(Snapshot::new(&a, "previous"));
        let at = now();
        apply_result(&mut a, true, false, Err(Failure::Offline), &s);
        assert!(a.enabled && a.next >= at + 30);
        assert_eq!(a.last.as_ref().unwrap().freshness, "Stale");
        let ok = Snapshot::new(&a, "live");
        apply_result(&mut a, true, false, Ok(("one".into(), ok)), &s);
        assert!(a.enabled && a.failures == 0 && a.status == "Connected");
        assert_eq!(a.last.as_ref().unwrap().source, "live");
        apply_result(&mut a, true, false, Err(Failure::Auth), &s);
        assert!(!a.enabled);
        assert_eq!(a.identity, "one");
    }
    #[test]
    fn transitions_are_scoped_to_bucket_and_period() {
        let mut account = Account::new("codex", "sample");
        let s = Settings::default();
        let mut snap = Snapshot::new(&account, "unit test");
        snap.metrics.push(Metric {
            kind: "Remaining".into(),
            unit: "%".into(),
            period: "5h".into(),
            value: 45,
            reset: Some(snap.retrieved - 1),
            bucket: "first".into(),
        });
        account.last = Some(snap.clone());
        snap.metrics[0].value = 29;
        assert_eq!(event(&account, &s, &snap), Some("Low"));
        account.last = Some(snap.clone());
        assert_eq!(event(&account, &s, &snap), None);
        snap.metrics[0].value = 9;
        assert_eq!(event(&account, &s, &snap), Some("Critical"));
        snap.metrics[0].value = 100;
        snap.metrics[0].reset = Some(snap.retrieved + 1200);
        assert_eq!(event(&account, &s, &snap), Some("Reset"));
        snap.metrics[0].bucket = "second".into();
        assert_eq!(event(&account, &s, &snap), None);
    }
    #[test]
    fn retries_and_alert_throttle() {
        assert_eq!(backoff(1, Failure::Timeout), 60);
        assert_eq!(backoff(100, Failure::Timeout), 3600);
        assert_eq!(backoff(2, Failure::Limit(462)), 462);
        let mut a = Account::new("codex", "a");
        let mut s = Settings::default();
        s.alerts.push("Low".into());
        assert!(alert(&s, &mut a, "Low"));
        assert!(!alert(&s, &mut a, "Low"));
        assert!(!alert(&s, &mut a, "Reset"));
    }
    #[tokio::test]
    async fn times_out() {
        let r = timed::<()>(Duration::from_millis(5), std::future::pending()).await;
        assert!(matches!(r, Err(Failure::Timeout)))
    }
}
