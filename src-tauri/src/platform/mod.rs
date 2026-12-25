//! What depends on the operating system. Each file offers the same functions:
//! set the wallpaper, set the lock screen picture, start at login, download on a timer.

use serde::Serialize;

#[cfg(unix)]
mod linux;
#[cfg(unix)]
pub use linux::*;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

/// Whether a separate lock screen picture is ready.
#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
// Windows is always ready, only Ubuntu goes through the first two states.
#[cfg_attr(windows, allow(dead_code))]
pub enum LockSupport {
    /// The GNOME extension has to be installed.
    Missing,
    /// Installed, works from the next login on.
    Relogin,
    Ready,
}
