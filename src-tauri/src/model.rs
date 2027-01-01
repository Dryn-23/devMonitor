use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
pub type Result<T> = std::result::Result<T, &'static str>;
pub fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}
pub const INVALID: &str = "Invalid selection or value.";
pub const DB: &str = "Unable to update local data.";
pub const AUTH: &str = "Authorization required";
#[derive(Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct CardStyle {
    pub accent: String,
    pub no_secondary: bool,
    pub no_tokens: bool,
    pub no_resets: bool,
}
pub fn color(v: &str) -> bool {
    v.len() == 7 && v.starts_with('#') && v[1..].bytes().all(|b| b.is_ascii_hexdigit())
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotifyRule {
    pub enabled: bool,
    pub low: u8,
    pub critical: u8,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub placement: String,
    pub magnet: u8,
    pub backdrop: String,
    pub custom_bg: String,
    pub bar: u8,
    pub speed: u16,
    pub borders: bool,
    pub shadow: bool,
    pub card_opacity: u8,
    pub heat_color: String,
    pub codex_color: String,
    pub tight: bool,
    pub notifications: bool,
    pub quiet: bool,
    pub quiet_start: u8,
    pub quiet_end: u8,
    pub cooldown: u16,
    pub rules: BTreeMap<String, NotifyRule>,
    pub github_mode: String,
    pub show_activity: bool,
    pub check_releases: bool,
    pub mode: String,
    pub layout: String,
    #[serde(default)]
    pub cards: BTreeMap<String, CardStyle>,
    pub max_height: u16,
    pub peek: bool,
    pub theme: String,
    pub top: bool,
    pub tray: bool,
    pub startup: bool,
    pub minimized: bool,
    pub monitor: String,
    pub opacity: u8,
    pub dense: bool,
    pub font: u8,
    pub radius: u8,
    pub animate: bool,
    pub accent: String,
    pub interval: i64,
    pub overrides: BTreeMap<String, i64>,
    pub auto: bool,
    pub cache: bool,
    pub pause_offline: bool,
    pub low: u8,
    pub critical: u8,
    pub alerts: Vec<String>,
    pub username: String,
    pub weeks: u8,
    pub heatmap: bool,
    pub private_activity: bool,
    pub github_collapsed: bool,
    pub retention: u16,
    pub fit: bool,
    pub snap: bool,
    pub shortcut: bool,
}
impl Default for Settings {
    fn default() -> Self {
        serde_json::from_value(json!({
 "placement":"Custom","magnet":12,"backdrop":"Solid","customBg":"#141629","bar":4,"speed":320,"borders":true,"shadow":false,"cardOpacity":100,"heatColor":"#4ade80","codexColor":"#818cf8","tight":false,"notifications":true,"quiet":false,"quietStart":22,"quietEnd":7,"cooldown":15,"rules":{},"githubMode":"Compact","showActivity":false,"checkReleases":false,"mode":"Standard","layout":"Widget","maxHeight":760,"peek":false,"theme":"Dark","top":true,"tray":true,"startup":false,"minimized":false,"monitor":"Primary","opacity":100,"dense":true,"font":100,"radius":8,"animate":true,"accent":"#818CF8",
 "interval":60,"overrides":{},"auto":true,"cache":true,"pauseOffline":true,"low":30,"critical":10,"alerts":[],"username":"Dryn-23","weeks":32,"heatmap":true,"privateActivity":false,"githubCollapsed":false,"retention":30,"fit":true,"snap":true,"shortcut":true
 })).expect("default settings")
    }
}
pub fn valid_login(n: &str) -> bool {
    (1..=39).contains(&n.len())
        && n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        && !n.starts_with('-')
        && !n.ends_with('-')
        && !n.contains("--")
}
impl Settings {
    pub fn interval_for(&self, p: &str) -> i64 {
        self.overrides
            .get(p)
            .copied()
            .unwrap_or(self.interval)
            .max(if p == "github" { 300 } else { 60 })
    }
    pub fn patched(&self, p: Value) -> Result<Self> {
        let mut v = json!(self);
        for (k, value) in p.as_object().ok_or(INVALID)? {
            v[k] = value.clone()
        }
        let s: Self = serde_json::from_value(v).map_err(|_| INVALID)?;
        if !matches!(
            s.placement.as_str(),
            "Custom"
                | "Top left"
                | "Top center"
                | "Top right"
                | "Middle left"
                | "Middle right"
                | "Bottom left"
                | "Bottom center"
                | "Bottom right"
        ) || !(1..=64).contains(&s.magnet)
            || !matches!(s.backdrop.as_str(), "Solid" | "Translucent" | "Mica")
            || !(2..=9).contains(&s.bar)
            || !(80..=700).contains(&s.speed)
            || !(35..=100).contains(&s.card_opacity)
            || ![&s.custom_bg, &s.heat_color, &s.codex_color]
                .iter()
                .all(|v| color(v))
            || s.rules.len() > 32
            || s.rules.iter().any(|(id, r)| {
                uuid::Uuid::parse_str(id).is_err()
                    || r.low > 100
                    || r.critical >= r.low
                    || r.critical == 0
            })
            || s.quiet_start > 23
            || s.quiet_end > 23
            || !(1..=1440).contains(&s.cooldown)
            || !matches!(
                s.github_mode.as_str(),
                "Compact" | "Hidden" | "Daily" | "Detailed"
            )
            || s.monitor.chars().any(char::is_control)
            || !matches!(s.mode.as_str(), "Standard" | "Ultra" | "Detailed")
            || !matches!(s.layout.as_str(), "Narrow" | "Widget" | "Wide")
            || !(180..=760).contains(&s.max_height)
            || !matches!(
                s.theme.as_str(),
                "Dark" | "System" | "Light" | "OLED" | "Custom"
            )
            || s.cards.len() > 32
            || s.cards.iter().any(|(id, c)| {
                uuid::Uuid::parse_str(id).is_err() || !c.accent.is_empty() && !color(&c.accent)
            })
            || s.monitor.len() > 100
            || !(45..=100).contains(&s.opacity)
            || !(90..=125).contains(&s.font)
            || s.radius > 16
            || s.accent.len() != 7
            || !s.accent.starts_with('#')
            || !s.accent[1..].bytes().all(|c| c.is_ascii_hexdigit())
            || !(60..=86400).contains(&s.interval)
            || s.overrides.iter().any(|(k, v)| {
                !matches!(k.as_str(), "github" | "codex")
                    || !(60..=86400).contains(v)
                    || (*v < 300 && k == "github")
            })
            || s.critical == 0
            || s.critical >= s.low
            || s.low > 100
            || !valid_login(&s.username)
            || !(12..=53).contains(&s.weeks)
            || !(1..=365).contains(&s.retention)
            || s.alerts.len() > 6
            || s.alerts.iter().any(|x| {
                !matches!(
                    x.as_str(),
                    "Low" | "Critical" | "Reset" | "Authorization" | "Failure" | "Restored"
                )
            })
        {
            return Err(INVALID);
        }
        Ok(s)
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Metric {
    pub kind: String,
    pub value: u64,
    pub unit: String,
    pub period: String,
    pub reset: Option<i64>,
    pub bucket: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Day {
    pub date: String,
    pub count: u64,
    pub level: u8,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Activity {
    pub repo: String,
    pub action: String,
    pub date: String,
    pub private: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub provider: String,
    pub account: String,
    pub source: String,
    pub quality: String,
    pub retrieved: i64,
    pub freshness: String,
    pub metrics: Vec<Metric>,
    pub days: Vec<Day>,
    pub activity: Vec<Activity>,
}
impl Snapshot {
    pub fn new(a: &Account, source: &str) -> Self {
        Self {
            provider: a.provider.clone(),
            account: a.id.clone(),
            source: source.into(),
            quality: "Measured".into(),
            retrieved: now(),
            freshness: "Connected".into(),
            metrics: vec![],
            days: vec![],
            activity: vec![],
        }
    }
    pub fn numeric(&self) -> Self {
        Self {
            days: vec![],
            activity: vec![],
            freshness: "Cached".into(),
            provider: self.provider.clone(),
            account: self.account.clone(),
            source: self.source.clone(),
            quality: self.quality.clone(),
            retrieved: self.retrieved,
            metrics: self.metrics.clone(),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub provider: String,
    pub name: String,
    pub pinned: bool,
    pub hidden: bool,
    pub collapsed: bool,
    pub enabled: bool,
    pub status: String,
    pub message: String,
    pub next: i64,
    #[serde(skip)]
    pub last: Option<Snapshot>,
    #[serde(default)]
    pub identity: String,
    #[serde(default)]
    pub failures: u32,
    #[serde(default)]
    pub notified: BTreeMap<String, i64>,
}
impl Account {
    pub fn new(provider: &str, name: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            provider: provider.into(),
            name: name.into(),
            pinned: false,
            hidden: false,
            collapsed: false,
            enabled: false,
            status: AUTH.into(),
            message: String::new(),
            next: 0,
            last: None,
            identity: String::new(),
            failures: 0,
            notified: BTreeMap::new(),
        }
    }
    pub fn job(&self) -> Self {
        // Provider reads never need historical metrics or the GitHub calendar.
        Self {
            id: self.id.clone(),
            provider: self.provider.clone(),
            identity: self.identity.clone(),
            enabled: self.enabled,
            name: String::new(),
            pinned: false,
            hidden: false,
            collapsed: false,
            status: String::new(),
            message: String::new(),
            next: 0,
            last: None,
            failures: self.failures,
            notified: BTreeMap::new(),
        }
    }
    pub fn view(&self) -> Value {
        let mut v = json!(self);
        let o = v.as_object_mut().unwrap();
        for k in ["identity", "failures", "notified"] {
            o.remove(k);
        }
        v["last"] = json!(self.last);
        v["linked"] = json!(!self.identity.is_empty());
        v
    }
}
pub fn nickname(s: &str) -> Result<String> {
    let n = s.trim();
    if n.is_empty() || n.chars().count() > 30 || n.chars().any(char::is_control) {
        return Err(INVALID);
    }
    Ok(n.into())
}
#[cfg(test)]
mod validation {
    use super::*;
    #[test]
    fn rejects_invalid_settings_without_mutation() {
        let s = Settings::default();
        for input in [
            json!({"critical":31}),
            json!({"username":"../bad"}),
            json!({"opacity":0}),
            json!({"interval":0}),
            json!({"token":"unrecognized"}),
            json!({"overrides":{"github":2}}),
        ] {
            assert!(s.patched(input).is_err());
        }
        assert_eq!(s.interval_for("github"), 300);
        assert_eq!(s.interval_for("codex"), 60);
        assert!(s.patched(json!({"overrides":{"github":360}})).is_ok());
    }
}
#[test]
fn rejects_unreadable_style_ranges() {
    let s = Settings::default();
    assert!(s.patched(json!({"theme":"OLED","bar":7})).is_ok());
    assert!(s.patched(json!({"speed":20,"customBg":"url()"})).is_err());
}
