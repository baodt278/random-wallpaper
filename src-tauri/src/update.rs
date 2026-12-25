//! Updates from GitHub Releases: download the package, compare it with the SHA-256 GitHub publishes, install.
//! Ubuntu installs the .deb through `pkexec apt-get` (the system asks for the password), Windows runs the .exe.

use crate::{app, lang::tr, trf};
use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path, time::Duration};

fn latest() -> String {
    format!("https://api.github.com/repos/{}/releases/latest", app::REPO)
}

/// Packages only ever come from this repository, whatever address the answer contains.
fn download_prefix() -> String {
    format!("https://github.com/{}/releases/download/", app::REPO)
}

const MAX_SIZE: u64 = 200 * 1024 * 1024;

#[derive(Serialize, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub page: String,
    pub size: u64,
    #[serde(skip)]
    url: String,
    #[serde(skip)]
    sha256: String,
}

fn agent(timeout: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(timeout))
        .user_agent(app::ID)
        .build()
}

fn numbers(v: &str) -> Vec<u64> {
    v.trim_start_matches('v')
        .split(['.', '-', '+'])
        .take(3)
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

fn suffix() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "aarch64") => "_arm64-setup.exe",
        ("windows", _) => "_x64-setup.exe",
        (_, "aarch64") => "_arm64.deb",
        _ => "_amd64.deb",
    }
}

/// The package for this computer in GitHub's answer, None when nothing is newer.
fn pick(release: &serde_json::Value, current: &str) -> Option<UpdateInfo> {
    let tag = release["tag_name"].as_str()?;
    if release["draft"] == true || release["prerelease"] == true || numbers(tag) <= numbers(current)
    {
        return None;
    }
    // A release can exist before its packages are uploaded. Then there is no update yet.
    let asset = release["assets"]
        .as_array()?
        .iter()
        .find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(suffix())))?;
    let url = asset["browser_download_url"].as_str()?.to_string();
    let sha256 = asset["digest"]
        .as_str()?
        .strip_prefix("sha256:")?
        .to_lowercase();
    (url.starts_with(&download_prefix()) && sha256.len() == 64).then(|| UpdateInfo {
        version: tag.trim_start_matches('v').into(),
        page: release["html_url"].as_str().unwrap_or_default().into(),
        size: asset["size"].as_u64().unwrap_or(0),
        url,
        sha256,
    })
}

pub fn check() -> Result<Option<UpdateInfo>> {
    if app::REPO.is_empty() {
        return Ok(None);
    }
    let response = agent(20)
        .get(&latest())
        .set("Accept", "application/vnd.github+json")
        .call();
    let body = match response {
        Ok(r) => r.into_string()?,
        // No release has been made yet.
        Err(ureq::Error::Status(404, _)) => return Ok(None),
        Err(e) => bail!(trf!(
            "Could not check for updates: {e}",
            "Không kiểm tra được bản mới: {e}"
        )),
    };
    Ok(pick(
        &serde_json::from_str(&body)?,
        env!("CARGO_PKG_VERSION"),
    ))
}

fn download(info: &UpdateInfo, dir: &Path) -> Result<std::path::PathBuf> {
    let mut data = Vec::with_capacity(info.size.min(MAX_SIZE) as usize);
    agent(600)
        .get(&info.url)
        .call()?
        .into_reader()
        .take(MAX_SIZE)
        .read_to_end(&mut data)?;
    let hash: String = Sha256::digest(&data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if hash != info.sha256 {
        bail!(tr(
            "The download does not match GitHub's SHA-256, update cancelled",
            "File tải về không khớp mã SHA-256 của GitHub, đã huỷ cập nhật"
        ));
    }
    let path = dir.join(format!("update_{}{}", info.version, suffix()));
    std::fs::write(&path, data)?;
    Ok(path)
}

/// Downloads and installs the newest version. On Ubuntu the app has to be reopened afterwards.
/// On Windows the installer is now running and the app must quit at once, or its files cannot be replaced.
pub fn apply() -> Result<()> {
    let info =
        check()?.ok_or_else(|| anyhow!(tr("Already up to date", "Đang dùng bản mới nhất")))?;
    let dir = tempfile::Builder::new().prefix("app-update-").tempdir()?;
    let path = download(&info, dir.path())?;
    install(&path)?;
    // The Windows installer is still reading this file, so it must stay.
    #[cfg(windows)]
    let _ = dir.keep();
    Ok(())
}

/// /P shows only a progress bar, /R reopens the app when done.
#[cfg(windows)]
fn install(path: &Path) -> Result<()> {
    std::process::Command::new(path)
        .args(["/P", "/R"])
        .spawn()
        .map_err(|e| {
            anyhow!(trf!(
                "Could not start the installer: {e}",
                "Không chạy được bộ cài: {e}"
            ))
        })?;
    Ok(())
}

#[cfg(unix)]
fn install(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    // apt reads the file as the user _apt, so the folder and the file must be readable for everyone.
    let open = |p: &Path, mode| std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode));
    open(path.parent().unwrap(), 0o755)?;
    open(path, 0o644)?;
    let out = std::process::Command::new("pkexec")
        .args(["apt-get", "install", "-y"])
        .arg(path)
        .output()
        .map_err(|e| {
            anyhow!(trf!(
                "Could not run pkexec: {e}",
                "Không chạy được pkexec: {e}"
            ))
        })?;
    match out.status.code() {
        Some(0) => Ok(()),
        // 126: the password dialog was cancelled, 127: the password was not accepted.
        Some(126 | 127) => bail!(tr("Update cancelled", "Đã huỷ cập nhật")),
        _ => {
            let text = String::from_utf8_lossy(&out.stderr);
            let last = text.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("?");
            bail!(trf!(
                "Install failed: {last}",
                "Cài bản cập nhật lỗi: {last}"
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release(tag: &str, url: &str) -> serde_json::Value {
        json!({ "tag_name": tag, "html_url": "x", "assets": [{
            "name": format!("App_9{}", suffix()), "size": 5, "browser_download_url": url,
            "digest": format!("sha256:{}", "a".repeat(64)) }] })
    }

    #[test]
    fn picks_only_newer_trusted_packages() {
        let url = format!("{}v0.10.0/a.deb", download_prefix());
        assert_eq!(
            pick(&release("v0.10.0", &url), "0.9.9").unwrap().version,
            "0.10.0"
        );
        assert!(pick(&release("v0.9.9", &url), "0.9.9").is_none());
        assert!(pick(&release("v0.9.8", &url), "0.9.9").is_none());
        assert!(pick(&release("v1.0.0", "https://evil.example/a.deb"), "0.9.9").is_none());
        let mut no_hash = release("v1.0.0", &url);
        no_hash["assets"][0]["digest"] = json!(null);
        assert!(pick(&no_hash, "0.9.9").is_none());
    }
}
