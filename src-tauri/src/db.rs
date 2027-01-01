use crate::model::*;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::path::Path;
pub struct Db {
    conn: Connection,
    pub settings: Settings,
    pub accounts: Vec<Account>,
}
impl Db {
    pub fn open(dir: &Path) -> Result<Self> {
        let conn = Connection::open(dir.join("monitor.sqlite")).map_err(|_| DB)?;
        conn.execute_batch("PRAGMA foreign_keys=ON;PRAGMA trusted_schema=OFF;PRAGMA secure_delete=ON;PRAGMA journal_mode=WAL;").map_err(|_|DB)?;
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|_| DB)?;
        match version {
            0 => conn
                .execute_batch(include_str!("../migrations/001.sql"))
                .map_err(|_| DB)?,
            1 => (),
            _ => return Err(DB),
        }
        conn.execute_batch("CREATE TABLE IF NOT EXISTS notices(account TEXT REFERENCES accounts(id) ON DELETE CASCADE,at INTEGER NOT NULL,kind TEXT NOT NULL);CREATE TABLE IF NOT EXISTS placement(screen TEXT PRIMARY KEY,x REAL NOT NULL,y REAL NOT NULL);").map_err(|_| DB)?;
        let settings = load_settings(&conn)?;
        let mut accounts = vec![];
        {
            let mut q = conn
                .prepare("SELECT profile,latest FROM accounts ORDER BY priority")
                .map_err(|_| DB)?;
            let mut rows = q.query([]).map_err(|_| DB)?;
            while let Some(row) = rows.next().map_err(|_| DB)? {
                let mut a: Account =
                    serde_json::from_str(&row.get::<_, String>(0).map_err(|_| DB)?)
                        .map_err(|_| DB)?;
                if let Some(raw) = row.get::<_, Option<String>>(1).map_err(|_| DB)? {
                    let mut last: Snapshot = serde_json::from_str(&raw).map_err(|_| DB)?;
                    if last.account != a.id || last.provider != a.provider {
                        return Err(DB);
                    }
                    last.freshness = "Cached".into();
                    a.last = Some(last);
                }
                if matches!(a.status.as_str(), "Connected" | "Synchronizing") {
                    a.status = if !a.enabled {
                        AUTH
                    } else if a.last.is_some() {
                        "Cached"
                    } else {
                        "Unavailable"
                    }
                    .into()
                }
                accounts.push(a)
            }
        }
        Ok(Self {
            conn,
            settings,
            accounts,
        })
    }
    pub fn account(&self, id: &str) -> Result<&Account> {
        self.accounts.iter().find(|a| a.id == id).ok_or(INVALID)
    }
    pub fn edit(&mut self, id: &str) -> Result<&mut Account> {
        self.accounts.iter_mut().find(|a| a.id == id).ok_or(INVALID)
    }
    pub fn reset_layout(&mut self) -> Result<()> {
        let mut ids = Vec::new();
        for row in self
            .conn
            .prepare("SELECT id FROM accounts ORDER BY rowid")
            .map_err(|_| DB)?
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|_| DB)?
        {
            ids.push(row.map_err(|_| DB)?)
        }
        let old = self.accounts.clone();
        let cards = std::mem::take(&mut self.settings.cards);
        self.accounts
            .sort_by_key(|a| ids.iter().position(|id| id == &a.id));
        for a in &mut self.accounts {
            if a.provider != "github" {
                a.pinned = false;
                a.collapsed = false;
                a.hidden = false;
            }
        }
        if self.persist(None).is_err() {
            self.accounts = old;
            self.settings.cards = cards;
            return Err(DB);
        }
        Ok(())
    }
    pub fn record_notice(&self, id: Option<&str>, kind: &str) {
        if self
            .conn
            .execute(
                "INSERT INTO notices(account,at,kind) VALUES(?,?,?)",
                params![id, now(), kind],
            )
            .is_ok()
        {
            let _=self.conn.execute("DELETE FROM notices WHERE rowid NOT IN (SELECT rowid FROM notices ORDER BY rowid DESC LIMIT 50)",[]);
        }
    }
    pub fn notices(&self) -> Result<Vec<(i64, String, String)>> {
        let mut q = self
            .conn
            .prepare(
                "SELECT at,coalesce(account,''),kind FROM notices ORDER BY rowid DESC LIMIT 50",
            )
            .map_err(|_| DB)?;
        q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|_| DB)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|_| DB)
    }
    pub fn location(&self, screen: &str) -> Option<(f64, f64)> {
        self.conn
            .query_row("SELECT x,y FROM placement WHERE screen=?", [screen], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .ok()
    }
    pub fn remember(&self, screen: &str, x: f64, y: f64) {
        if self.location(screen) != Some((x, y)) {
            let _ = self.conn.execute(
                "INSERT OR REPLACE INTO placement VALUES(?,?,?)",
                params![screen, x, y],
            );
        }
    }
    pub fn bounds(&self) -> Option<[i32; 4]> {
        self.conn
            .query_row("SELECT value FROM bounds", [], |r| r.get::<_, String>(0))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
    }
    pub fn bounds_save(&self, b: [i32; 4]) -> Result<()> {
        if self.bounds() != Some(b) {
            self.conn
                .execute(
                    "INSERT OR REPLACE INTO bounds VALUES(1,?)",
                    [json!(b).to_string()],
                )
                .map_err(|_| DB)?;
        }
        Ok(())
    }
    // The scheduler changes only one profile. Avoid serializing the other
    // accounts, rewriting settings, or scanning account IDs on every poll.
    pub fn sync_result(&self, id: &str, success: bool) -> Result<()> {
        let a = self.account(id)?;
        let tx = self.conn.unchecked_transaction().map_err(|_| DB)?;
        let profile = serde_json::to_string(a).map_err(|_| DB)?;
        let updated = if success {
            let snap = a
                .last
                .as_ref()
                .filter(|s| s.account == a.id && s.provider == a.provider)
                .ok_or(DB)?;
            let n = tx
                .execute(
                    "UPDATE accounts SET profile=?,latest=? WHERE id=?",
                    params![profile, serde_json::to_string(snap).map_err(|_| DB)?, id],
                )
                .map_err(|_| DB)?;
            insert(&tx, snap)?;
            tx.execute(
                "DELETE FROM history WHERE at < ?",
                [now() - 86400 * i64::from(self.settings.retention)],
            )
            .map_err(|_| DB)?;
            n
        } else {
            tx.execute(
                "UPDATE accounts SET profile=? WHERE id=?",
                params![profile, id],
            )
            .map_err(|_| DB)?
        };
        if updated != 1 {
            return Err(DB);
        }
        tx.commit().map_err(|_| DB)
    }
    pub fn persist(&self, sample: Option<&Snapshot>) -> Result<()> {
        let tx = self.conn.unchecked_transaction().map_err(|_| DB)?;
        tx.execute(
            "INSERT OR REPLACE INTO settings VALUES(1,?)",
            [json!(self.settings).to_string()],
        )
        .map_err(|_| DB)?;
        for (i, a) in self.accounts.iter().enumerate() {
            tx.execute("INSERT INTO accounts VALUES(?1,?2,?3,?4) ON CONFLICT(id) DO UPDATE SET priority=?2,profile=?3,latest=?4",
 params![a.id,i as i64,serde_json::to_string(a).map_err(|_|DB)?,a.last.as_ref().map(serde_json::to_string).transpose().map_err(|_|DB)?]).map_err(|_|DB)?;
        }
        let ids: Vec<_> = self.accounts.iter().map(|a| &a.id).collect();
        tx.execute(
            "DELETE FROM accounts WHERE id NOT IN (SELECT value FROM json_each(?))",
            [json!(ids).to_string()],
        )
        .map_err(|_| DB)?;
        if let Some(s) = sample {
            insert(&tx, s)?;
        }
        tx.execute(
            "DELETE FROM history WHERE at < ?",
            [now() - 86400 * i64::from(self.settings.retention)],
        )
        .map_err(|_| DB)?;
        tx.commit().map_err(|_| DB)
    }
    pub fn history(&self, id: &str) -> Result<Vec<Snapshot>> {
        self.account(id)?;
        let mut stmt = self
            .conn
            .prepare("SELECT data FROM history WHERE account=? ORDER BY at DESC LIMIT 96")
            .map_err(|_| DB)?;
        let mut rows = stmt.query([id]).map_err(|_| DB)?;
        let mut result = vec![];
        while let Some(row) = rows.next().map_err(|_| DB)? {
            result.push(
                serde_json::from_str(&row.get::<_, String>(0).map_err(|_| DB)?).map_err(|_| DB)?,
            )
        }
        result.reverse();
        Ok(result)
    }
    pub fn export(&self, dir: &Path) -> Result<String> {
        use std::io::Write;
        let path = dir.join(format!("history-{}.json", now()));
        let mut out = std::io::BufWriter::new(std::fs::File::create_new(&path).map_err(|_| DB)?);
        let mut stmt = self
            .conn
            .prepare("SELECT data FROM history ORDER BY at")
            .map_err(|_| DB)?;
        let mut rows = stmt.query([]).map_err(|_| DB)?;
        out.write_all(b"[").map_err(|_| DB)?;
        let mut first = true;
        while let Some(row) = rows.next().map_err(|_| DB)? {
            let s: Snapshot =
                serde_json::from_str(&row.get::<_, String>(0).map_err(|_| DB)?).map_err(|_| DB)?;
            if !first {
                out.write_all(b",").map_err(|_| DB)?
            }
            first = false;
            serde_json::to_writer(&mut out, &s.numeric()).map_err(|_| DB)?;
        }
        out.write_all(b"]")
            .and_then(|_| out.flush())
            .map_err(|_| DB)?;
        Ok(path.display().to_string())
    }
    pub fn backup(&self, dir: &Path) -> Result<()> {
        let temp = dir.join(format!("{}.tmp", uuid::Uuid::new_v4()));
        self.conn
            .backup("main", &temp, None::<fn(rusqlite::backup::Progress)>)
            .map_err(|_| DB)?;
        validate(&temp)?;
        std::fs::rename(temp, dir.join("backup.sqlite")).map_err(|_| DB)
    }
    pub fn restore(&mut self, dir: &Path) -> Result<()> {
        let source = validate(&dir.join("backup.sqlite"))?;
        let mut settings = load_settings(&source)?;
        // Restoring cannot grant permissions, register startup or retarget an account.
        settings.username = self.settings.username.clone();
        settings.private_activity = self.settings.private_activity;
        settings.startup = self.settings.startup;
        let tx = self.conn.unchecked_transaction().map_err(|_| DB)?;
        tx.execute(
            "INSERT OR REPLACE INTO settings VALUES(1,?)",
            [json!(settings).to_string()],
        )
        .map_err(|_| DB)?;
        for a in &self.accounts {
            let Some(raw) = source
                .query_row("SELECT profile FROM accounts WHERE id=?", [&a.id], |r| {
                    r.get::<_, String>(0)
                })
                .optional()
                .map_err(|_| DB)?
            else {
                continue;
            };
            let prior: Account = serde_json::from_str(&raw).map_err(|_| DB)?;
            if prior.identity != a.identity || prior.provider != a.provider {
                continue;
            }
            tx.execute("DELETE FROM history WHERE account=?", [&a.id])
                .map_err(|_| DB)?;
            let mut stmt = source
                .prepare("SELECT data FROM history WHERE account=? AND at>=?")
                .map_err(|_| DB)?;
            let mut rows = stmt
                .query(params![a.id, now() - 86400 * i64::from(settings.retention)])
                .map_err(|_| DB)?;
            while let Some(row) = rows.next().map_err(|_| DB)? {
                let s: Snapshot = serde_json::from_str(&row.get::<_, String>(0).map_err(|_| DB)?)
                    .map_err(|_| DB)?;
                if s.account != a.id || s.provider != a.provider {
                    return Err(DB);
                }
                insert(&tx, &s)?;
            }
        }
        tx.commit().map_err(|_| DB)?;
        self.settings = settings;
        Ok(())
    }
}
fn insert(c: &Connection, s: &Snapshot) -> Result<()> {
    c.execute(
        "INSERT OR REPLACE INTO history VALUES(?,?,?)",
        params![
            s.account,
            s.retrieved,
            serde_json::to_string(&s.numeric()).map_err(|_| DB)?
        ],
    )
    .map(|_| ())
    .map_err(|_| DB)
}
fn load_settings(c: &Connection) -> Result<Settings> {
    let raw = c
        .query_row("SELECT value FROM settings", [], |r| r.get::<_, String>(0))
        .optional()
        .map_err(|_| DB)?;
    match raw {
        None => Ok(Settings::default()),
        Some(v) => Settings::default().patched(serde_json::from_str::<Value>(&v).map_err(|_| DB)?),
    }
}
fn validate(path: &Path) -> Result<Connection> {
    let c = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| DB)?;
    c.execute_batch("PRAGMA trusted_schema=OFF;")
        .map_err(|_| DB)?;
    if c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
        .map_err(|_| DB)?
        != "ok"
    {
        return Err(DB);
    }
    Ok(c)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simulated_day_keeps_all_samples_and_bounds_chart_reads() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../migrations/001.sql"))
            .unwrap();
        let mut db = Db {
            conn: db,
            settings: Settings::default(),
            accounts: vec![Account::new("codex", "one"), Account::new("codex", "two")],
        };
        db.persist(None).unwrap();
        let base = now() - 86400;
        for minute in 0..1440 {
            for i in 0..2 {
                let a = &mut db.accounts[i];
                let id = a.id.clone();
                let mut snapshot = Snapshot::new(a, "test");
                snapshot.retrieved = base + minute * 60;
                a.last = Some(snapshot);
                db.sync_result(&id, true).unwrap();
            }
        }
        let rows: i64 = db
            .conn
            .query_row("SELECT count(*) FROM history", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 2880);
        for a in &db.accounts {
            let chart = db.history(&a.id).unwrap();
            assert_eq!(chart.len(), 96);
            assert!(chart.iter().all(|s| s.account == a.id));
            assert_eq!(chart.last().unwrap().retrieved, base + 1439 * 60);
        }
    }
    #[test]
    fn single_account_sync_leaves_others_alone_and_preserves_last_on_failure() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&dir).unwrap();
        let mut db = Db::open(&dir).unwrap();
        let mut a = Account::new("codex", "A");
        let b = Account::new("github", "B");
        a.identity = "bound".into();
        a.enabled = true;
        db.accounts = vec![a.clone(), b.clone()];
        db.persist(None).unwrap();
        db.edit(&b.id).unwrap().name = "unsaved".into();
        db.edit(&a.id).unwrap().last = Some(Snapshot::new(&b, "mismatch"));
        assert!(db.sync_result(&a.id, true).is_err());
        db.edit(&a.id).unwrap().last = Some(Snapshot::new(&a, "test"));
        db.sync_result(&a.id, true).unwrap();
        db.edit(&a.id).unwrap().status = "Offline".into();
        db.sync_result(&a.id, false).unwrap();
        drop(db);
        let db = Db::open(&dir).unwrap();
        let row = db.account(&a.id).unwrap();
        assert_eq!(row.identity, "bound");
        assert_eq!(row.status, "Offline");
        assert_eq!(row.last.as_ref().unwrap().freshness, "Cached");
        assert_eq!(db.history(&a.id).unwrap().len(), 1);
        assert_eq!(db.account(&b.id).unwrap().name, "B");
        assert!(db.history(&b.id).unwrap().is_empty());
    }
    #[test]
    fn history_is_bounded_in_order_and_excludes_activity() {
        let path = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&path).unwrap();
        let mut db = Db::open(&path).unwrap();
        let a = Account::new("github", "Example");
        db.accounts.push(a.clone());
        db.persist(None).unwrap();
        let mut s = Snapshot::new(&a, "unit test");
        s.activity.push(Activity {
            repo: "private-repo".into(),
            action: "PR".into(),
            date: "2026-12-30".into(),
            private: true,
        });
        let base = now() - 120;
        for n in 0..100 {
            s.retrieved = base + n;
            insert(&db.conn, &s).unwrap();
        }
        let history = db.history(&a.id).unwrap();
        assert_eq!(history.len(), 96);
        assert_eq!(history[0].retrieved, base + 4);
        assert_eq!(history[95].retrieved, base + 99);
        assert!(history.iter().all(|s| s.activity.is_empty()));
        let out = db.export(&path).unwrap();
        let raw = std::fs::read_to_string(out).unwrap();
        assert!(!raw.contains("private-repo"));
        assert_eq!(
            serde_json::from_str::<Vec<Snapshot>>(&raw).unwrap().len(),
            100
        );
    }
    #[test]
    fn migration_retention_restore_and_isolation() {
        let path = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&path).unwrap();
        let mut db = Db::open(&path).unwrap();
        let mut a = Account::new("codex", "Alpha");
        a.enabled = true;
        a.status = "Connected".into();
        a.identity = "private-id".into();
        let b = Account::new("codex", "Beta");
        let s = Snapshot::new(&a, "test");
        a.last = Some(s.clone());
        db.accounts = vec![a.clone(), b.clone()];
        db.settings.mode = "Ultra".into();
        db.persist(Some(&s)).unwrap();
        let mut old = s.clone();
        old.retrieved -= 86400 * 60;
        db.persist(Some(&old)).unwrap();
        db.backup(&path).unwrap();
        drop(db);
        let mut db = Db::open(&path).unwrap();
        assert_eq!(db.settings.mode, "Ultra");
        assert_eq!(db.accounts[0].status, "Cached");
        assert_eq!(db.history(&a.id).unwrap().len(), 1);
        assert!(db.history(&b.id).unwrap().is_empty());
        let out = db.export(&path).unwrap();
        assert!(!std::fs::read_to_string(out).unwrap().contains("private-id"));
        db.settings.mode = "Detailed".into();
        db.accounts.remove(0);
        db.persist(None).unwrap();
        db.restore(&path).unwrap();
        assert_eq!(db.settings.mode, "Ultra");
        assert_eq!(db.accounts.len(), 1);
        assert!(db.history(&a.id).is_err());
    }
}
#[test]
fn layout_history_and_notice_isolation() {
    let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&dir).unwrap();
    let mut d = Db::open(&dir).unwrap();
    let mut a = Account::new("codex", "First");
    let mut b = Account::new("codex", "Second");
    a.identity = "one".into();
    b.identity = "two".into();
    d.accounts = vec![a.clone(), b.clone()];
    let sample = Snapshot::new(&a, "test");
    d.persist(Some(&sample)).unwrap();
    d.accounts.reverse();
    d.accounts[1].hidden = true;
    d.accounts[0].pinned = true;
    d.settings.cards.insert(
        a.id.clone(),
        CardStyle {
            accent: "#FFAABB".into(),
            ..Default::default()
        },
    );
    d.persist(None).unwrap();
    d.remember("west", 12.5, 81.0);
    d.remember("east", 9.0, 3.5);
    for _ in 0..60 {
        d.record_notice(Some(&a.id), "Low")
    }
    drop(d);
    let mut db = Db::open(&dir).unwrap();
    assert!(db.accounts[1].hidden && db.accounts[0].pinned);
    assert_eq!(db.settings.cards[&a.id].accent, "#FFAABB");
    assert_eq!(db.notices().unwrap().len(), 50);
    assert_eq!(db.location("west"), Some((12.5, 81.)));
    db.reset_layout().unwrap();
    assert_eq!(db.accounts[0].identity, "one");
    assert_eq!(db.accounts[1].identity, "two");
    assert!(db.settings.cards.is_empty() && !db.accounts[0].hidden && !db.accounts[1].pinned);
    assert_eq!(db.history(&a.id).unwrap().len(), 1);
    db.accounts.remove(0);
    db.persist(None).unwrap();
    assert!(db.notices().unwrap().is_empty());
    drop(db);
    std::fs::remove_dir_all(dir).unwrap()
}
