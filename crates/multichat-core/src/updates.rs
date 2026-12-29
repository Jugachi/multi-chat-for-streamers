//! Checks GitHub Releases for newer versions of Multi-Chat so users get notified
//! when an update is available. Fails silently when offline or rate-limited.

use crate::hub::Hub;
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const RELEASES_API: &str = "https://api.github.com/repos/Jugachi/multi-chat-for-streamers/releases/latest";
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub url: String,
}

/// Spawns a background task that checks GitHub Releases on startup and every 6 hours.
pub fn spawn(hub: Arc<Hub>, http: reqwest::Client) {
    tokio::spawn(async move {
        loop {
            if let Ok(Some(info)) = check_once(&http, CURRENT_VERSION).await {
                hub.set_update(info);
            }
            tokio::time::sleep(CHECK_INTERVAL).await;
        }
    });
}

async fn check_once(http: &reqwest::Client, current: &str) -> anyhow::Result<Option<UpdateInfo>> {
    let res = http
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", concat!("multi-chat/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(10))
        .send()
        .await?;
    if !res.status().is_success() {
        return Ok(None);
    }
    let data: Value = res.json().await?;
    Ok(parse_release(&data, current))
}

pub fn parse_release(data: &Value, current: &str) -> Option<UpdateInfo> {
    if data["draft"].as_bool() == Some(true) || data["prerelease"].as_bool() == Some(true) {
        return None;
    }
    let tag = data["tag_name"].as_str()?.trim();
    let url = data["html_url"].as_str()?.trim();
    if tag.is_empty() || !url.starts_with("https://") {
        return None;
    }
    if !is_newer(current, tag) {
        return None;
    }
    Some(UpdateInfo {
        current: normalize_version(current).to_string(),
        latest: normalize_version(tag).to_string(),
        url: url.to_string(),
    })
}

fn normalize_version(v: &str) -> &str {
    v.trim().trim_start_matches(['v', 'V'])
}

/// Parses `"v2.1.0-beta.1"` into `((2, 1, 0), is_prerelease)`.
fn parse_semver(v: &str) -> Option<((u64, u64, u64), bool)> {
    let v = normalize_version(v);
    let (core, is_pre) = match v.split_once(['-', '+']) {
        Some((c, rest)) => (c, v.as_bytes()[c.len()] == b'-' && !rest.is_empty()),
        None => (v, false),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(((major, minor, patch), is_pre))
}

/// Returns true if `latest` is strictly newer than `current`.
pub fn is_newer(current: &str, latest: &str) -> bool {
    let (Some((c_num, c_pre)), Some((l_num, l_pre))) = (parse_semver(current), parse_semver(latest)) else {
        return false;
    };
    match l_num.cmp(&c_num) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        // Stable release (not pre) is newer than a pre-release of the same version.
        std::cmp::Ordering::Equal => c_pre && !l_pre,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn compares_semver_versions() {
        assert!(is_newer("2.0.0", "v2.0.1"));
        assert!(is_newer("2.0.0", "v2.1.0"));
        assert!(is_newer("2.2.0", "v2.10.0"));
        assert!(is_newer("2.0.0-beta.1", "v2.0.0"));
        assert!(!is_newer("2.0.0", "v2.0.0"));
        assert!(!is_newer("2.1.0", "v2.0.9"));
        assert!(!is_newer("2.0.0", "v2.0.0-rc.1"));
        assert!(!is_newer("2.0.0", "invalid"));
    }

    #[test]
    fn parses_github_release_payload() {
        let release = json!({
            "tag_name": "v2.1.0",
            "html_url": "https://github.com/Jugachi/multi-chat-for-streamers/releases/tag/v2.1.0",
            "draft": false,
            "prerelease": false
        });
        assert_eq!(
            parse_release(&release, "2.0.0"),
            Some(UpdateInfo {
                current: "2.0.0".into(),
                latest: "2.1.0".into(),
                url: "https://github.com/Jugachi/multi-chat-for-streamers/releases/tag/v2.1.0".into(),
            })
        );
        assert_eq!(parse_release(&release, "2.1.0"), None);

        let pre = json!({ "tag_name": "v3.0.0", "html_url": "https://github.com/x", "prerelease": true });
        assert_eq!(parse_release(&pre, "2.0.0"), None);
    }
}
