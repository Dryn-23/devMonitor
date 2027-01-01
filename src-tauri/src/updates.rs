//! Public release metadata only. Executables are never downloaded or run.
use crate::model::{INVALID, Result};
use serde::Deserialize;
const UNAVAILABLE: &str = "Could not check releases. Try again later.";
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}
fn version(tag: &str) -> Option<[u32; 3]> {
    let n = tag.strip_prefix('v').unwrap_or(tag);
    let parts = n
        .split('.')
        .map(|x| x.parse::<u32>().ok())
        .collect::<Option<Vec<_>>>()?;
    let [a, b, c]: [u32; 3] = parts.try_into().ok()?;
    (format!("{a}.{b}.{c}") == n).then_some([a, b, c])
}
pub async fn check() -> Result<Option<String>> {
    let mut res = reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10))
        .user_agent(concat!("DevMonitor/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| UNAVAILABLE)?
        .get("https://api.github.com/repos/Dryn-23/devMonitor/releases?per_page=20")
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    if !res.status().is_success() {
        return Err(UNAVAILABLE);
    }
    let mut buf = vec![];
    while let Some(chunk) = res.chunk().await.map_err(|_| UNAVAILABLE)? {
        if buf.len() + chunk.len() > 2_097_152 {
            return Err(UNAVAILABLE);
        }
        buf.extend_from_slice(&chunk)
    }
    let releases: Vec<Release> = serde_json::from_slice(&buf).map_err(|_| UNAVAILABLE)?;
    let current = version(env!("CARGO_PKG_VERSION")).ok_or(INVALID)?;
    Ok(releases
        .iter()
        .filter(|r| !r.draft)
        .filter_map(|r| version(&r.tag_name).map(|v| (v, r)))
        .filter(|(v, _)| v > &current)
        .max_by_key(|(v, _)| *v)
        .map(|(_, r)| {
            format!(
                "{} available{} · See About",
                r.tag_name,
                if r.prerelease { " (preview)" } else { "" }
            )
        }))
}
#[test]
fn accepts_numeric_tags_only() {
    assert_eq!(version("v0.3.1"), Some([0, 3, 1]));
    assert_eq!(version("v0.3.1/path"), None);
    assert_eq!(version("v0.3.1.5"), None);
    assert_eq!(version("1.0.0-rc.1"), None)
}
