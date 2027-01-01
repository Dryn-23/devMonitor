mod codex;
pub use codex::Sessions;
mod github;
use crate::model::*;
use serde_json::{Value, json};
use std::path::Path;
use tauri::AppHandle;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Automatic,
    Manual,
    SignIn,
    Brave,
}
impl Trigger {
    pub fn interactive(self) -> bool {
        matches!(self, Self::SignIn | Self::Brave)
    }
}
pub fn has_brave() -> bool {
    codex::brave_path().is_some()
}
#[derive(Debug, Clone, Copy)]
pub enum Failure {
    Auth,
    Offline,
    Timeout,
    Limit(i64),
    Invalid,
    Identity,
    MissingCli,
    Secure,
    Unavailable,
    Duplicate,
    Browser,
}
impl Failure {
    pub fn public(self) -> (&'static str, &'static str) {
        match self {
            Self::Browser => (
                "Error",
                "Could not open the selected browser. Check its installation.",
            ),
            Self::Auth => (
                AUTH,
                "Authorization missing or expired. Reconnect to continue.",
            ),
            Self::Offline => ("Offline", "Network unavailable."),
            Self::Timeout => ("Error", "Request timed out."),
            Self::Limit(_) => (
                "Error",
                "Provider throttled requests. Waiting before retrying.",
            ),
            Self::Identity => (
                AUTH,
                "Account changed or identity missing. Use a separate profile.",
            ),
            Self::Duplicate => (AUTH, "This account already belongs to another profile."),
            Self::MissingCli => ("Unavailable", "Supported Codex CLI was not found."),
            Self::Invalid => ("Error", "Provider returned inconsistent data."),
            Self::Secure => (
                "Error",
                "Secure profile unavailable. Check Windows credentials.",
            ),
            Self::Unavailable => ("Unavailable", "No supported reading was available."),
        }
    }
}
pub type Read<T> = std::result::Result<T, Failure>;
#[derive(Clone, Copy)]
pub enum Provider {
    Codex,
    Github,
    Unsupported(&'static str, &'static str, &'static str),
}
const ALL: [Provider; 5] = [
    Provider::Codex,
    Provider::Unsupported("claude", "Claude Desktop", "Claude"),
    Provider::Unsupported("claudeCode", "Claude Code", "Claude"),
    Provider::Unsupported("google", "Antigravity", "Google"),
    Provider::Github,
];
pub fn registry() -> Vec<Value> {
    ALL.iter().map(|p| p.capability()).collect()
}
impl Provider {
    pub fn get(id: &str) -> Result<Self> {
        ALL.into_iter()
            .find(|p| match p {
                Self::Codex => id == "codex",
                Self::Github => id == "github",
                Self::Unsupported(key, ..) => id == *key,
            })
            .ok_or(INVALID)
    }
    pub fn capability(self) -> Value {
        match self {
            Self::Codex => {
                json!({"id":"codex","name":"Codex","group":"Codex","method":"ChatGPT · Browser sign-in","metrics":["remaining","lifetimeTokens"],"minimum":60,"reason":"Uses the Codex CLI with a separate secure profile. Windows sign-in opens in your browser. Available windows and token totals depend on your plan."})
            }
            Self::Github => {
                json!({"id":"github","name":"GitHub","group":"GitHub","method":"Windows Credential Manager","metrics":["calendar","activity","streak"],"minimum":300,"reason":"GitHub GraphQL needs a read-only token. Dates use UTC."})
            }
            Self::Unsupported(id, name, group) => {
                json!({"id":id,"name":name,"group":group,"method":null,"metrics":[],"minimum":0,"reason":"This service requires adult eligibility. Connections are unavailable."})
            }
        }
    }
    pub async fn read(
        self,
        app: &AppHandle,
        dir: &Path,
        a: &Account,
        s: &Settings,
        trigger: Trigger,
    ) -> Read<(String, Snapshot)> {
        let result = match self {
            Self::Codex => codex::read(app, dir, a, trigger).await?,
            Self::Github => github::read(a, s).await?,
            _ => return Err(Failure::Unavailable),
        };
        if result.0.is_empty() || (!a.identity.is_empty() && result.0 != a.identity) {
            return Err(Failure::Identity);
        }
        Ok(result)
    }
    pub async fn disconnect(self, dir: &Path, a: &Account) -> Read<()> {
        match self {
            Self::Codex => codex::disconnect(dir, a).await,
            Self::Github => github::disconnect(),
            _ => Err(Failure::Unavailable),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_denies_unavailable() {
        let caps = registry();
        assert_eq!(caps.len(), 5);
        assert_eq!(caps.iter().filter(|p| p["method"].is_null()).count(), 3);
        assert!(Provider::get("unknown").is_err())
    }
    #[test]
    fn error_boundary() {
        assert_eq!(Failure::Auth.public().0, AUTH);
        let mut a = Account::new("codex", "First");
        a.identity = "secret-marker".into();
        assert!(!a.view().to_string().contains("secret-marker"));
    }
}
