use super::*;
use reqwest::{Client, header::HeaderMap};
use time::{Date, Duration, OffsetDateTime};
use windows_sys::Win32::Security::Credentials::*;
use zeroize::Zeroizing;

const TARGET: windows_sys::core::PCWSTR = windows_sys::w!("DevMonitor/GitHub");
fn token() -> Read<Zeroizing<String>> {
    let mut ptr = std::ptr::null_mut();
    // Only read the fixed DevMonitor generic credential. Windows stores UI password blobs as UTF-16.
    unsafe {
        if CredReadW(TARGET, CRED_TYPE_GENERIC, 0, &mut ptr) == 0 || ptr.is_null() {
            return Err(Failure::Auth);
        }
        let blob = (*ptr).CredentialBlob;
        let len = (*ptr).CredentialBlobSize as usize;
        let value = if !blob.is_null() && (2..=1024).contains(&len) && len.is_multiple_of(2) {
            let bytes = std::slice::from_raw_parts(blob, len);
            let words = Zeroizing::new(
                bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|b| u16::from_le_bytes(*b))
                    .collect::<Vec<_>>(),
            );
            let text = words.strip_suffix(&[0]).unwrap_or(&words);
            String::from_utf16(text).ok().map(Zeroizing::new)
        } else {
            None
        };
        CredFree(ptr.cast());
        value
            .filter(|s| {
                s.starts_with("github_pat_")
                    && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            })
            .ok_or(Failure::Auth)
    }
}
pub fn disconnect() -> Read<()> {
    if unsafe { CredDeleteW(TARGET, CRED_TYPE_GENERIC, 0) } == 0
        && std::io::Error::last_os_error().raw_os_error() != Some(1168)
    {
        return Err(Failure::Secure);
    }
    Ok(())
}
const QUERY: &str = r#"query Monitor($login:String!) {
 viewer { id }
 user(login:$login) { id login contributionsCollection {
 contributionCalendar { weeks { contributionDays { date contributionCount contributionLevel } } }
 commitContributionsByRepository(maxRepositories:5) { repository { id nameWithOwner isPrivate } contributions(first:5) { nodes { occurredAt commitCount } } }
 pullRequestContributions(first:8) { nodes { occurredAt pullRequest { number repository { nameWithOwner isPrivate } } } }
 } } }"#;
const RECENT: &str = r#"query Recent($ids:[ID!]!, $author:ID!) {
 nodes(ids:$ids) { ... on Repository { nameWithOwner isPrivate defaultBranchRef { target { ... on Commit { history(first:3, author:{id:$author}) {nodes{abbreviatedOid committedDate}} } } } } }
}"#;
fn delay(headers: &HeaderMap) -> Option<i64> {
    let h = |k: &str| headers.get(k)?.to_str().ok();
    let retry = h("retry-after").and_then(|s| {
        s.parse::<i64>().ok().or_else(|| {
            httpdate::parse_http_date(s).ok().map(|d| {
                d.duration_since(std::time::SystemTime::now())
                    .unwrap_or_default()
                    .as_secs() as i64
                    + 1
            })
        })
    });
    let reset = if h("x-ratelimit-remaining") == Some("0") {
        Some(
            h("x-ratelimit-reset")
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(now() + 60)
                .saturating_sub(now()),
        )
    } else {
        None
    };
    retry.max(reset).map(|d| d.max(1))
}
async fn query(client: &Client, auth: &str, q: &str, vars: Value) -> Read<Value> {
    let response = client
        .post("https://api.github.com/graphql")
        .bearer_auth(auth)
        .json(&json!({"query":q,"variables":vars}))
        .send()
        .await
        .map_err(|e| {
            if e.is_timeout() {
                Failure::Timeout
            } else {
                Failure::Offline
            }
        })?;
    if response.status().as_u16() == 401 {
        return Err(Failure::Auth);
    }
    if let Some(d) = delay(response.headers()) {
        return Err(Failure::Limit(d));
    }
    if matches!(response.status().as_u16(), 429 | 403) {
        return Err(Failure::Limit(60));
    }
    if !response.status().is_success() {
        return Err(Failure::Unavailable);
    }
    let v = response
        .json::<Value>()
        .await
        .map_err(|_| Failure::Invalid)?;
    if let Some(errors) = v["errors"].as_array().filter(|e| !e.is_empty()) {
        return Err(if errors.iter().any(|e| e["type"] == "RATE_LIMITED") {
            Failure::Limit(60)
        } else {
            Failure::Unavailable
        });
    }
    Ok(v["data"].clone())
}
pub async fn read(a: &Account, s: &Settings) -> Read<(String, Snapshot)> {
    let client = Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10))
        .user_agent(concat!("DevMonitor/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| Failure::Secure)?;
    let auth = token()?;
    let data = query(&client, &auth, QUERY, json!({"login":s.username})).await?;
    let user = &data["user"];
    let viewer = data["viewer"]["id"].as_str().ok_or(Failure::Auth)?;
    if !user["login"]
        .as_str()
        .is_some_and(|n| n.eq_ignore_ascii_case(&s.username))
    {
        return Err(Failure::Identity);
    }
    let owner = user["id"].as_str().ok_or(Failure::Identity)?;
    let identity = json!([viewer, owner]).to_string();
    if !a.identity.is_empty() && identity != a.identity {
        return Err(Failure::Identity);
    }
    let cc = &user["contributionsCollection"];
    let mut snap = Snapshot::new(a, "GitHub GraphQL · UTC");
    calendar(
        &mut snap,
        &cc["contributionCalendar"],
        OffsetDateTime::now_utc().date(),
    )?;
    let mut ids = vec![];
    for repo in list(&cc["commitContributionsByRepository"]) {
        let r = &repo["repository"];
        if allowed(r, s) {
            ids.push(r["id"].clone());
            for c in list(&repo["contributions"]["nodes"]) {
                if let Some(n) = c["commitCount"].as_u64() {
                    event(&mut snap, r, &c["occurredAt"], format!("{n} commits"))
                }
            }
        }
    }
    for pr in list(&cc["pullRequestContributions"]["nodes"]) {
        let r = &pr["pullRequest"]["repository"];
        if allowed(r, s)
            && let Some(n) = pr["pullRequest"]["number"].as_u64()
        {
            event(&mut snap, r, &pr["occurredAt"], format!("PR #{n}"))
        }
    }
    if !ids.is_empty() {
        match query(&client, &auth, RECENT, json!({"ids":ids,"author":owner})).await {
            Ok(v) => {
                for r in list(&v["nodes"]) {
                    if allowed(r, s) {
                        for c in list(&r["defaultBranchRef"]["target"]["history"]["nodes"]) {
                            if let Some(sha) = c["abbreviatedOid"].as_str() {
                                event(&mut snap, r, &c["committedDate"], format!("Commit {sha}"))
                            }
                        }
                    }
                }
            }
            Err(Failure::Unavailable) => {}
            Err(e) => return Err(e),
        }
    }
    snap.activity.sort_by(|a, b| b.date.cmp(&a.date));
    Ok((identity, snap))
}
fn allowed(r: &Value, s: &Settings) -> bool {
    r["isPrivate"] == false || s.private_activity && r["isPrivate"] == true
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn event(s: &mut Snapshot, r: &Value, d: &Value, action: String) {
    if let (Some(repo), Some(date)) = (
        r["nameWithOwner"].as_str(),
        d.as_str().and_then(|d| d.get(..10)),
    ) {
        s.activity.push(Activity {
            repo: repo.into(),
            action,
            date: date.into(),
            private: r["isPrivate"] == true,
        })
    }
}
fn calendar(s: &mut Snapshot, v: &Value, today: Date) -> Read<()> {
    // A one-year interval can overlap 54 Sunday-based calendar weeks,
    // including a partial week on each side of a leap year.
    const MAX_CALENDAR_DAYS: usize = 54 * 7;
    let mut dates = vec![];
    for w in list(&v["weeks"]) {
        for d in list(&w["contributionDays"]) {
            let date = d["date"]
                .as_str()
                .and_then(|d| {
                    Date::parse(d, time::macros::format_description!("[year]-[month]-[day]")).ok()
                })
                .ok_or(Failure::Invalid)?;
            if date > today {
                continue;
            }
            let count = d["contributionCount"]
                .as_u64()
                .filter(|n| *n <= u32::MAX as u64)
                .ok_or(Failure::Invalid)?;
            let level = match d["contributionLevel"].as_str() {
                Some("NONE") => 0,
                Some("FIRST_QUARTILE") => 1,
                Some("SECOND_QUARTILE") => 2,
                Some("THIRD_QUARTILE") => 3,
                Some("FOURTH_QUARTILE") => 4,
                _ => return Err(Failure::Invalid),
            };
            dates.push((date, count, level));
        }
    }
    dates.sort_unstable();
    if dates.is_empty()
        || dates.len() > MAX_CALENDAR_DAYS
        || dates.last().unwrap().0 != today
        || dates
            .windows(2)
            .any(|w| w[1].0 - w[0].0 != Duration::days(1))
    {
        return Err(Failure::Invalid);
    }
    let mut current = 0;
    let mut longest = 0;
    for &(date, count, level) in &dates {
        if count > 0 {
            current += 1;
            longest = longest.max(current)
        } else if date != today {
            current = 0
        }
        s.days.push(Day {
            date: date.to_string(),
            count,
            level,
        });
    }
    for (kind, start) in [
        ("Today", today),
        (
            "Week",
            today - Duration::days(today.weekday().number_days_from_monday() as i64),
        ),
        ("Month", today.replace_day(1).unwrap()),
        ("Year", today.replace_ordinal(1).unwrap()),
    ] {
        if dates[0].0 <= start {
            s.metrics.push(Metric {
                kind: kind.into(),
                value: dates.iter().filter(|d| d.0 >= start).map(|d| d.1).sum(),
                unit: "contributions".into(),
                period: "UTC".into(),
                bucket: String::new(),
                reset: None,
            })
        }
    }
    for (kind, value) in [("Streak", current), ("Longest", longest)] {
        s.metrics.push(Metric {
            kind: kind.into(),
            value,
            unit: "days".into(),
            period: "Calendar".into(),
            bucket: String::new(),
            reset: None,
        })
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_calendar_with_boundary_weeks() {
        let mut s = Snapshot::new(&Account::new("github", "sample"), "test");
        let start = time::macros::date!(2025 - 12 - 28);
        let weeks: Vec<_> = (0..53)
            .map(|w| {
                let days: Vec<_> = (0..7)
                    .map(|d| {
                        json!({
                            "date":(start+Duration::days(w*7+d)).to_string(),
                            "contributionCount":1,"contributionLevel":"FIRST_QUARTILE"
                        })
                    })
                    .collect();
                json!({"contributionDays":days})
            })
            .collect();
        let today = time::macros::date!(2027 - 01 - 02);
        let mut response = json!({"weeks":weeks});
        calendar(&mut s, &response, today).unwrap();
        assert_eq!(s.days.len(), 371);
        assert_eq!(
            s.metrics.iter().find(|m| m.kind == "Year").unwrap().value,
            2
        );
        assert_eq!(
            s.metrics.iter().find(|m| m.kind == "Streak").unwrap().value,
            371
        );
        response["weeks"][0]["contributionDays"]
            .as_array_mut()
            .unwrap()
            .remove(3);
        assert!(matches!(
            calendar(&mut s, &response, today),
            Err(Failure::Invalid)
        ));
    }
    #[test]
    fn rate_headers() {
        let mut h = HeaderMap::new();
        h.insert("retry-after", "321".parse().unwrap());
        assert_eq!(delay(&h), Some(321));
        h.insert("x-ratelimit-remaining", "0".parse().unwrap());
        h.insert(
            "x-ratelimit-reset",
            (now() + 600).to_string().parse().unwrap(),
        );
        assert!(delay(&h).unwrap() > 590)
    }
    #[test]
    fn streak_and_periods() {
        let mut snap = Snapshot::new(&Account::new("github", "a"), "test");
        let today = time::macros::date!(2026 - 01 - 05);
        let days:Vec<_>=[1,2,3,0,1,4,0].into_iter().enumerate().map(|(i,n)|json!({"date":(today-Duration::days(6-i as i64)).to_string(),"contributionCount":n,"contributionLevel":if n==0{"NONE"}else{"FIRST_QUARTILE"}})).collect();
        calendar(
            &mut snap,
            &json!({"weeks":[{"contributionDays":days}]}),
            today,
        )
        .unwrap();
        let m = |k: &str| snap.metrics.iter().find(|m| m.kind == k).unwrap().value;
        assert_eq!(
            (
                m("Today"),
                m("Week"),
                m("Month"),
                m("Year"),
                m("Streak"),
                m("Longest")
            ),
            (0, 0, 8, 8, 2, 3)
        );
        assert!(calendar(&mut snap, &Value::Null, today).is_err());
    }
}
