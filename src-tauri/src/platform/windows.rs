//! Windows 11: the wallpaper through IDesktopWallpaper, the lock screen picture through the WinRT LockScreen.

use super::LockSupport;
use crate::lang::tr;
use anyhow::{bail, Context, Result};
use std::{io::Write, os::windows::process::CommandExt, path::Path, process::Command};
use windows::{
    core::HSTRING,
    Storage::StorageFile,
    System::UserProfile::LockScreen,
    Win32::{
        System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED},
        UI::Shell::{DesktopWallpaper, IDesktopWallpaper, DWPOS_FILL},
    },
};
use windows_registry::CURRENT_USER;

pub const FORMATS: &[&str] = &["jpg", "jpeg", "png", "bmp"];

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "RandomWallpaper";

pub fn default_folders() -> Vec<String> {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    vec![format!(r"{root}\Web\Wallpaper")]
}

/// COM belongs to a thread, so to be safe every call gets a thread of its own.
fn in_com<T: Send>(f: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    std::thread::scope(|s| {
        s.spawn(|| {
            unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
            f()
        })
        .join()
        .expect("COM thread panicked")
    })
}

pub fn set_wallpaper(path: &Path) -> Result<()> {
    in_com(|| unsafe {
        let desktop: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
        // No monitor named = every monitor.
        desktop.SetWallpaper(None, &HSTRING::from(path))?;
        desktop.SetPosition(DWPOS_FILL)?;
        Ok(())
    })
    .context(tr(
        "Windows refused the wallpaper",
        "Windows không nhận ảnh nền",
    ))
}

pub fn set_lock(path: &Path) -> Result<()> {
    in_com(|| {
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path))?.join()?;
        LockScreen::SetImageFileAsync(&file)?.join()?;
        Ok(())
    })
    .context(tr(
        "Windows refused the lock screen picture",
        "Windows không nhận ảnh khoá",
    ))
}

pub fn lock_support() -> LockSupport {
    LockSupport::Ready
}

pub fn set_lock_support(_on: bool) -> Result<LockSupport> {
    Ok(LockSupport::Ready)
}

/// Tauri reports the path in its `\\?\` form, and Windows silently skips a Run entry written that way.
fn login_command(exe: &Path) -> String {
    format!("\"{}\" --shuffle", dunce::simplified(exe).display())
}

pub fn autostart() -> bool {
    CURRENT_USER
        .open(RUN)
        .and_then(|k| k.get_string(NAME))
        .is_ok()
}

pub fn set_autostart(on: bool) -> Result<()> {
    let key = CURRENT_USER.create(RUN)?;
    if on {
        let exe = tauri::utils::platform::current_exe()?;
        key.set_string(NAME, login_command(&exe))?;
    } else if autostart() {
        key.remove_value(NAME)?;
    }
    Ok(())
}

// ---- The download timer ----

const TASK: &str = "Random Wallpaper Download";
/// Keeps a console window from flashing up when schtasks is called.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn schtasks(args: &[&str]) -> Result<()> {
    let out = Command::new("schtasks")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    if !out.status.success() {
        bail!("schtasks: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}

/// XML, because the command line of schtasks can neither turn off the rule "do not run on battery"
/// nor turn on "run as soon as possible after a missed start".
fn task_xml(exe: &str) -> String {
    let exe = exe
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Random Wallpaper: download new pictures</Description></RegistrationInfo>
  <Triggers>
    <TimeTrigger>
      <Repetition><Interval>PT3H</Interval></Repetition>
      <StartBoundary>2026-01-01T00:10:00</StartBoundary>
      <Enabled>true</Enabled>
    </TimeTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author"><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <ExecutionTimeLimit>PT1H</ExecutionTimeLimit>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author"><Exec><Command>{exe}</Command><Arguments>--download</Arguments></Exec></Actions>
</Task>
"#
    )
}

pub fn set_daily(on: bool) -> Result<()> {
    if on {
        let exe = tauri::utils::platform::current_exe()?;
        let mut file = tempfile::Builder::new().suffix(".xml").tempfile()?;
        // schtasks insists on UTF-16 with a byte order mark at the start.
        file.write_all(&[0xFF, 0xFE])?;
        for unit in task_xml(&dunce::simplified(&exe).to_string_lossy()).encode_utf16() {
            file.write_all(&unit.to_le_bytes())?;
        }
        // Close the file first, or schtasks cannot open it.
        let path = file.into_temp_path();
        schtasks(&[
            "/Create",
            "/F",
            "/TN",
            TASK,
            "/XML",
            &path.to_string_lossy(),
        ])
        .context(tr(
            "Windows refused the daily download schedule",
            "Windows không nhận lịch tải ảnh mỗi ngày",
        ))
    } else if schtasks(&["/Query", "/TN", TASK]).is_ok() {
        schtasks(&["/Delete", "/F", "/TN", TASK])
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_command_has_a_path_that_windows_runs() {
        let command = r#""C:\My Apps\random-wallpaper.exe" --shuffle"#;
        for exe in [
            r"\\?\C:\My Apps\random-wallpaper.exe",
            r"C:\My Apps\random-wallpaper.exe",
        ] {
            assert_eq!(login_command(Path::new(exe)), command);
        }
    }

    /// Only for build machines: really registers with the Task Scheduler and removes it again.
    #[test]
    #[ignore = "changes the scheduled tasks of this computer"]
    fn registers_and_removes_the_daily_task() {
        set_daily(true).unwrap();
        set_daily(true).unwrap();
        assert!(schtasks(&["/Query", "/TN", TASK]).is_ok());
        set_daily(false).unwrap();
        assert!(schtasks(&["/Query", "/TN", TASK]).is_err());
        set_daily(false).unwrap();
    }
}
