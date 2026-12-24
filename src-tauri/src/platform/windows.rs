//! Windows 11: ảnh nền qua IDesktopWallpaper, ảnh khoá qua WinRT LockScreen.

use super::LockSupport;
use crate::lang::tr;
use anyhow::{Context, Result};
use std::path::Path;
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

/// COM gắn với từng luồng, nên mỗi lần gọi dùng một luồng riêng cho chắc.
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
        // Không chỉ màn hình nào = đặt cho mọi màn hình.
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
        key.set_string(NAME, format!("\"{}\" --shuffle", exe.display()))?;
    } else if autostart() {
        key.remove_value(NAME)?;
    }
    Ok(())
}
