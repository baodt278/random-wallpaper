//! Phần phụ thuộc hệ điều hành. Mỗi file có cùng bộ hàm:
//! đặt ảnh nền, đặt ảnh khoá, chạy lúc đăng nhập, hẹn giờ tải ảnh.

use serde::Serialize;

#[cfg(unix)]
mod linux;
#[cfg(unix)]
pub use linux::*;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

/// Ảnh khoá riêng đã sẵn sàng chưa.
#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
// Windows luôn sẵn sàng, chỉ Ubuntu mới đi qua hai trạng thái đầu.
#[cfg_attr(windows, allow(dead_code))]
pub enum LockSupport {
    /// Cần cài tiện ích GNOME.
    Missing,
    /// Đã cài, có hiệu lực từ lần đăng nhập sau.
    Relogin,
    Ready,
}
