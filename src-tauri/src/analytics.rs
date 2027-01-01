use crate::{Core, model::*};
use rusqlite::{Connection, OpenFlags, params};
use std::{io::Write, path::Path};
use tauri::{AppHandle, Manager};

fn scan(
    dir: &Path,
    a: &Account,
    start: i64,
    end: i64,
    limit: i64,
    mut visit: impl FnMut(Snapshot) -> Result<()>,
) -> Result<()> {
    if start < 0 || end <= start || end - start > 367 * 86400 {
        return Err(INVALID);
    }
    let c =
        Connection::open_with_flags(dir.join("monitor.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| DB)?;
    let mut q = c
        .prepare(
            "SELECT at,data FROM history WHERE account=? AND at>=? AND at<? ORDER BY at LIMIT ?",
        )
        .map_err(|_| DB)?;
    let mut rows = q.query(params![a.id, start, end, limit]).map_err(|_| DB)?;
    while let Some(r) = rows.next().map_err(|_| DB)? {
        let s: Snapshot =
            serde_json::from_str(&r.get::<_, String>(1).map_err(|_| DB)?).map_err(|_| DB)?;
        if s.account != a.id
            || s.provider != a.provider
            || s.retrieved != r.get::<_, i64>(0).map_err(|_| DB)?
        {
            return Err(DB);
        }
        visit(s.numeric())?;
    }
    Ok(())
}
#[tauri::command]
pub async fn readings(app: AppHandle, id: String, start: i64, end: i64) -> Result<Vec<Snapshot>> {
    let c = app.state::<Core>();
    let a = c.db.lock().unwrap().account(&id)?.job();
    let mut rows = Vec::new();
    scan(&c.dir, &a, start, end, 512, |s| {
        rows.push(s);
        Ok(())
    })?;
    Ok(rows)
}
fn quote(v: &str) -> String {
    let prefix = if v.trim_start().starts_with(['=', '+', '-', '@']) {
        "'"
    } else {
        ""
    };
    format!("\"{prefix}{}\"", v.replace('"', "\"\""))
}
const FIELDS: [&str; 12] = [
    "nickname",
    "provider",
    "timestampUnix",
    "metric",
    "value",
    "unit",
    "scope",
    "source",
    "freshness",
    "period",
    "bucket",
    "resetUnix",
];
#[tauri::command]
pub async fn export_readings(
    app: AppHandle,
    ids: Vec<String>,
    start: i64,
    end: i64,
    format: String,
) -> Result<String> {
    let c = app.state::<Core>();
    let csv = match format.as_str() {
        "csv" => true,
        "json" => false,
        _ => return Err(INVALID),
    };
    let mut selected = vec![];
    {
        let d = c.db.lock().unwrap();
        if ids.is_empty() || ids.len() > d.accounts.len() {
            return Err(INVALID);
        }
        for id in ids {
            if selected.iter().any(|x: &Account| x.id == id) {
                return Err(INVALID);
            }
            let account = d.account(&id)?;
            let mut row = account.job();
            row.name = account.name.clone();
            selected.push(row);
        }
    }
    let path = c.dir.join(format!("readings-{}.{format}", now()));
    let mut out = std::io::BufWriter::new(std::fs::File::create_new(&path).map_err(|_| DB)?);
    if csv {
        writeln!(out, "{}", FIELDS.join(","))
    } else {
        write!(out, "[")
    }
    .map_err(|_| DB)?;
    let mut comma = false;
    for a in selected {
        scan(&c.dir, &a, start, end, -1, |s| {
            for m in s.metrics {
                let scope = if a.provider == "github" {
                    "GitHub contributions"
                } else {
                    "Provider account"
                };
                let values = serde_json::json!([
                    a.name,
                    a.provider,
                    s.retrieved,
                    m.kind,
                    m.value,
                    m.unit,
                    scope,
                    s.source,
                    s.freshness,
                    m.period,
                    m.bucket,
                    m.reset
                ]);
                let list = values.as_array().ok_or(DB)?;
                if csv {
                    let line = list
                        .iter()
                        .map(|v| match v {
                            serde_json::Value::String(t) => quote(t),
                            serde_json::Value::Null => String::new(),
                            _ => v.to_string(),
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    writeln!(out, "{line}").map_err(|_| DB)?;
                } else {
                    if comma {
                        write!(out, ",").map_err(|_| DB)?
                    }
                    let entry: serde_json::Map<String, serde_json::Value> = FIELDS
                        .into_iter()
                        .map(String::from)
                        .zip(list.iter().cloned())
                        .collect();
                    serde_json::to_writer(&mut out, &entry).map_err(|_| DB)?;
                    comma = true;
                }
            }
            Ok(())
        })?;
    }
    if !csv {
        write!(out, "]").map_err(|_| DB)?
    }
    out.flush().map_err(|_| DB)?;
    Ok(path.display().to_string())
}
#[test]
fn neutralizes_formulas() {
    assert_eq!(quote(" =1+\"x\""), "\"' =1+\"\"x\"\"\"");
}
#[test]
fn account_pages_exclude_other_readings_and_private_activity() {
    let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&dir).unwrap();
    let mut db = crate::Db::open(&dir).unwrap();
    let a = Account::new("codex", "A");
    let b = Account::new("codex", "B");
    db.accounts = vec![a.clone(), b.clone()];
    let mut s = Snapshot::new(&a, "test");
    s.activity.push(Activity {
        repo: "hidden".into(),
        private: true,
        action: "example".into(),
        date: "today".into(),
    });
    db.persist(Some(&s)).unwrap();
    let t = s.retrieved;
    let mut count = 0;
    scan(&dir, &a, t, t + 1, 512, |row| {
        count += 1;
        assert!(row.activity.is_empty());
        Ok(())
    })
    .unwrap();
    scan(&dir, &b, t, t + 1, 512, |_| Err(DB)).unwrap();
    scan(&dir, &a, t - 1, t, 512, |_| Err(DB)).unwrap();
    assert_eq!(count, 1);
    assert!(scan(&dir, &a, 10, 1, 512, |_| Ok(())).is_err());
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
