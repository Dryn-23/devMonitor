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
    pub fn persist(&self, sample: Option<&Snapshot>) -> Result<()> {
        let tx = self.conn.unchecked_transaction().map_err(|_| DB)?;
        tx.execute(
            "INSERT OR REPLACE INTO settings VALUES(1,?)",
            [json!(self.settings).to_string()],
        )
        .map_err(|_| DB)?;
        for (i, a) in self.accounts.iter().enumerate() {
            tx.execute("INSERT INTO accounts VALUES(?1,?2,?3,?4) ON CONFLICT(id) DO UPDATE SET priority=?2,profile=?3,latest=?4",
 params![a.id,i as i64,json!(a).to_string(),a.last.as_ref().map(|s|json!(s).to_string())]).map_err(|_|DB)?;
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
        params![s.account, s.retrieved, json!(s.numeric()).to_string()],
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
