//! Tự cập nhật từ GitHub Releases: tải gói cài, đối chiếu SHA-256 do GitHub công bố, rồi cài.
//! Ubuntu cài gói .deb bằng `pkexec apt-get` (hệ thống hỏi mật khẩu), Windows chạy bộ cài .exe.

use crate::{lang::tr, trf};
use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path, time::Duration};

const LATEST: &str = "https://api.github.com/repos/baodt278/random-wallpaper/releases/latest";
const DOWNLOAD_PREFIX: &str = "https://github.com/baodt278/random-wallpaper/releases/download/";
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
        .user_agent("random-wallpaper-updater")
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

/// Chọn gói phù hợp trong câu trả lời của GitHub; None nếu không có gì mới hơn.
fn pick(release: &serde_json::Value, current: &str) -> Option<UpdateInfo> {
    let tag = release["tag_name"].as_str()?;
    if release["draft"] == true || release["prerelease"] == true || numbers(tag) <= numbers(current)
    {
        return None;
    }
    // Release vừa tạo mà CI chưa đính kèm xong gói thì coi như chưa có.
    let asset = release["assets"]
        .as_array()?
        .iter()
        .find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(suffix())))?;
    let url = asset["browser_download_url"].as_str()?.to_string();
    let sha256 = asset["digest"]
        .as_str()?
        .strip_prefix("sha256:")?
        .to_lowercase();
    (url.starts_with(DOWNLOAD_PREFIX) && sha256.len() == 64).then(|| UpdateInfo {
        version: tag.trim_start_matches('v').into(),
        page: release["html_url"].as_str().unwrap_or_default().into(),
        size: asset["size"].as_u64().unwrap_or(0),
        url,
        sha256,
    })
}

pub fn check() -> Result<Option<UpdateInfo>> {
    let response = agent(20)
        .get(LATEST)
        .set("Accept", "application/vnd.github+json")
        .call();
    let body = match response {
        Ok(r) => r.into_string()?,
        // Chưa có bản phát hành nào.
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
    let path = dir.join(format!("random-wallpaper_{}{}", info.version, suffix()));
    std::fs::write(&path, data)?;
    Ok(path)
}

/// Tải và cài bản mới nhất. Ubuntu: xong thì ứng dụng cần mở lại.
/// Windows: bộ cài vừa được chạy, ứng dụng phải thoát ngay để nó ghi đè được file.
pub fn apply() -> Result<()> {
    let info =
        check()?.ok_or_else(|| anyhow!(tr("Already up to date", "Đang dùng bản mới nhất")))?;
    let dir = tempfile::Builder::new()
        .prefix("random-wallpaper-update-")
        .tempdir()?;
    let path = download(&info, dir.path())?;
    install(&path)?;
    // Bộ cài Windows còn đang đọc file này nên không xoá.
    #[cfg(windows)]
    let _ = dir.keep();
    Ok(())
}

/// /P: chỉ hiện thanh tiến trình; /R: cài xong mở lại ứng dụng.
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
    // apt đọc file bằng tài khoản _apt nên thư mục và file phải đọc được.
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
        // 126: bấm Huỷ ở hộp thoại mật khẩu; 127: không xác thực được.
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
            "name": format!("Random.Wallpaper_9{}", suffix()), "size": 5, "browser_download_url": url,
            "digest": format!("sha256:{}", "a".repeat(64)) }] })
    }

    #[test]
    fn picks_only_newer_trusted_packages() {
        let url = format!("{DOWNLOAD_PREFIX}v0.10.0/a.deb");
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
