//! Ubuntu (GNOME): ảnh đặt qua gsettings, ảnh khoá riêng cần tiện ích GNOME đi kèm.

use super::LockSupport;
use crate::{lang::tr, trf};
use anyhow::{anyhow, bail, Result};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub const FORMATS: &[&str] = &["jpg", "jpeg", "png", "webp"];

const BACKGROUND: &str = "org.gnome.desktop.background";
const SCREENSAVER: &str = "org.gnome.desktop.screensaver";
const EXTENSION: &str = "random-wallpaper@baodt278.github.io";
const EXTENSION_FILES: [(&str, &str); 2] = [
    ("metadata.json", include_str!("../../extension/metadata.json")),
    ("extension.js", include_str!("../../extension/extension.js")),
];

pub fn default_folders() -> Vec<String> {
    vec!["/usr/share/backgrounds".into()]
}

fn gsettings(args: &[&str]) -> Result<String> {
    let out = Command::new("gsettings").args(args).output().map_err(|e| {
        anyhow!(trf!(
            "Could not run gsettings: {e}",
            "Không chạy được gsettings: {e}"
        ))
    })?;
    if !out.status.success() {
        bail!("gsettings: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn set_picture(schema: &str, keys: &[&str], path: &Path) -> Result<()> {
    let uri = url::Url::from_file_path(path)
        .map_err(|_| anyhow!("not an absolute path: {}", path.display()))?;
    for key in keys {
        gsettings(&["set", schema, key, uri.as_str()])?;
    }
    // "none" nghĩa là chỉ tô màu, đặt ảnh cũng không hiện.
    if gsettings(&["get", schema, "picture-options"])? == "'none'" {
        gsettings(&["set", schema, "picture-options", "zoom"])?;
    }
    Ok(())
}

pub fn set_wallpaper(path: &Path) -> Result<()> {
    set_picture(BACKGROUND, &["picture-uri", "picture-uri-dark"], path)
}

pub fn set_lock(path: &Path) -> Result<()> {
    set_picture(SCREENSAVER, &["picture-uri"], path)
}

// ---- Tiện ích GNOME cho màn hình khoá ----

fn extension_dir() -> Result<PathBuf> {
    Ok(dirs::data_dir()
        .ok_or_else(|| anyhow!("no data directory"))?
        .join("gnome-shell/extensions")
        .join(EXTENSION))
}

/// Thêm hoặc bớt một mục trong danh sách dạng `['a', 'b']` mà gsettings in ra.
fn edit_list(list: &str, item: &str, add: bool) -> String {
    let mut items: Vec<&str> = list
        .trim_start_matches("@as ")
        .trim_matches(['[', ']'])
        .split(',')
        .map(|s| s.trim().trim_matches(['\'', '"']))
        .filter(|s| !s.is_empty() && *s != item)
        .collect();
    if add {
        items.push(item);
    }
    let quoted: Vec<String> = items.iter().map(|s| format!("'{s}'")).collect();
    format!("[{}]", quoted.join(", "))
}

fn edit_setting(key: &str, add: bool) -> Result<()> {
    let list = gsettings(&["get", "org.gnome.shell", key])?;
    let edited = edit_list(&list, EXTENSION, add);
    gsettings(&["set", "org.gnome.shell", key, &edited])?;
    Ok(())
}

pub fn lock_support() -> LockSupport {
    let current = extension_dir().is_ok_and(|dir| {
        EXTENSION_FILES
            .iter()
            .all(|(name, text)| fs::read_to_string(dir.join(name)).is_ok_and(|t| t == *text))
    });
    let enabled = gsettings(&["get", "org.gnome.shell", "enabled-extensions"])
        .is_ok_and(|l| l.contains(EXTENSION));
    if !current || !enabled {
        return LockSupport::Missing;
    }
    let info = Command::new("gnome-extensions")
        .args(["info", EXTENSION])
        .env("LC_ALL", "C")
        .output();
    let active = info.is_ok_and(|o| {
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .any(|l| l.trim() == "State: ACTIVE")
    });
    if active {
        LockSupport::Ready
    } else {
        LockSupport::Relogin
    }
}

pub fn set_lock_support(on: bool) -> Result<LockSupport> {
    let dir = extension_dir()?;
    if on {
        fs::create_dir_all(&dir)?;
        for (name, text) in EXTENSION_FILES {
            fs::write(dir.join(name), text)?;
        }
        // Ghi thẳng vào danh sách: `gnome-extensions enable` từ chối tiện ích
        // mà GNOME chưa thấy, và GNOME chỉ quét lại khi đăng nhập.
        edit_setting("disabled-extensions", false)?;
        edit_setting("enabled-extensions", true)?;
    } else {
        edit_setting("enabled-extensions", false)?;
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
    }
    Ok(lock_support())
}

// ---- Chạy lúc đăng nhập ----

fn autostart_file() -> Result<PathBuf> {
    Ok(dirs::config_dir()
        .ok_or_else(|| {
            anyhow!(tr(
                "Config directory not found",
                "Không tìm thấy thư mục cấu hình"
            ))
        })?
        .join("autostart/random-wallpaper.desktop"))
}

pub fn autostart() -> bool {
    autostart_file()
        .and_then(|f| Ok(fs::read_to_string(f)?))
        .is_ok_and(|t| {
            // Ứng dụng Startup Applications tắt bằng cách ghi thêm một trong hai dòng này.
            !t.contains("Hidden=true") && !t.contains("X-GNOME-Autostart-enabled=false")
        })
}

fn desktop_entry(exe: &str) -> String {
    // Hai lớp thoát ký tự: của chuỗi trong file .desktop và của dòng lệnh Exec.
    let exe: String = exe
        .chars()
        .map(|c| match c {
            '\\' => "\\\\\\\\".to_string(),
            '"' | '`' | '$' => format!("\\\\{c}"),
            '%' => "%%".to_string(),
            c => c.to_string(),
        })
        .collect();
    format!(
        "[Desktop Entry]\nType=Application\nName=Random Wallpaper\nExec=\"{exe}\" --shuffle\nIcon=random-wallpaper\nTerminal=false\n"
    )
}

pub fn set_autostart(on: bool) -> Result<()> {
    let file = autostart_file()?;
    if on {
        fs::create_dir_all(file.parent().unwrap())?;
        // Đường dẫn lúc khởi động: sau khi nâng cấp, Linux báo file đang chạy là "… (deleted)".
        let exe = tauri::utils::platform::current_exe()?;
        fs::write(&file, desktop_entry(&exe.to_string_lossy()))?;
    } else if file.exists() {
        fs::remove_file(&file)?;
    }
    Ok(())
}

// ---- Hẹn giờ tải ảnh ----

const TIMER: &str = "random-wallpaper-download.timer";
const SERVICE: &str = "random-wallpaper-download.service";

fn systemctl(args: &[&str]) -> Result<()> {
    let out = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .output()
        .map_err(|e| {
            anyhow!(trf!(
                "Could not run systemctl: {e}",
                "Không chạy được systemctl: {e}"
            ))
        })?;
    if !out.status.success() {
        bail!("systemctl: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}

fn units(exe: &str) -> [(&'static str, String); 2] {
    let path = exe.replace('%', "%%");
    let quoted = path
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "$$");
    // Gỡ ứng dụng rồi thì điều kiện không đạt, service tự bỏ qua chứ không báo lỗi.
    let service = format!(
        "[Unit]\nDescription=Random Wallpaper: download new pictures\nConditionPathExists={path}\n\n\
         [Service]\nType=oneshot\nNice=10\nExecStart=\"{quoted}\" --download\n"
    );
    // Persistent: lỡ giờ vì máy tắt hoặc ngủ thì chạy bù ngay khi có thể.
    let timer = "[Unit]\nDescription=Random Wallpaper: look for new pictures\n\n\
         [Timer]\nOnCalendar=*-*-* 00/3:00:00\nRandomizedDelaySec=20min\nPersistent=true\n\n\
         [Install]\nWantedBy=timers.target\n";
    [(SERVICE, service), (TIMER, timer.into())]
}

/// Gọi lại nhiều lần cũng được: mọi thứ đã đúng thì không làm gì.
pub fn set_daily(on: bool) -> Result<()> {
    let dir = dirs::config_dir()
        .ok_or_else(|| anyhow!("no config directory"))?
        .join("systemd/user");
    if on {
        let exe = tauri::utils::platform::current_exe()?;
        let units = units(&exe.to_string_lossy());
        let same = units
            .iter()
            .all(|(name, text)| fs::read_to_string(dir.join(name)).is_ok_and(|t| t == *text));
        if same && systemctl(&["is-active", "--quiet", TIMER]).is_ok() {
            return Ok(());
        }
        fs::create_dir_all(&dir)?;
        for (name, text) in units {
            fs::write(dir.join(name), text)?;
        }
        systemctl(&["daemon-reload"])?;
        systemctl(&["enable", TIMER])?;
        // restart chứ không phải start, để timer đang chạy nhận nội dung mới.
        systemctl(&["restart", TIMER])
    } else if dir.join(TIMER).exists() {
        let stopped = systemctl(&["disable", "--now", TIMER]);
        for name in [TIMER, SERVICE] {
            let _ = fs::remove_file(dir.join(name));
        }
        stopped.and(systemctl(&["daemon-reload"]))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_extension_lists() {
        assert_eq!(edit_list("@as []", "x", true), "['x']");
        assert_eq!(edit_list("@as []", "x", false), "[]");
        assert_eq!(edit_list("['a@b', 'x']", "x", true), "['a@b', 'x']");
        assert_eq!(edit_list("['a@b', 'x', 'c']", "x", false), "['a@b', 'c']");
    }

    #[test]
    fn writes_the_download_service() {
        let [(_, service), _] = units("/opt/my app/100%/a$b");
        assert!(service.contains("ConditionPathExists=/opt/my app/100%%/a$b\n"));
        assert!(service.contains("ExecStart=\"/opt/my app/100%%/a$$b\" --download\n"));
    }

    #[test]
    fn quotes_the_program_path() {
        let entry = desktop_entry("/opt/my app/100%/a$b");
        assert!(entry.contains("Exec=\"/opt/my app/100%%/a\\\\$b\" --shuffle\n"));
    }
}
