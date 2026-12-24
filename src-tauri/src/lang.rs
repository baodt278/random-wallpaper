//! Ngôn ngữ của thông báo gửi ra giao diện. Mặc định là tiếng Anh.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static VIETNAMESE: AtomicBool = AtomicBool::new(false);

pub fn set(code: &str) {
    VIETNAMESE.store(code == "vi", Relaxed);
}

pub fn vietnamese() -> bool {
    VIETNAMESE.load(Relaxed)
}

pub fn tr(en: &'static str, vi: &'static str) -> &'static str {
    if vietnamese() {
        vi
    } else {
        en
    }
}

/// Như `format!`, với hai mẫu câu. Biến được nhúng thẳng trong mẫu: `{path}`.
#[macro_export]
macro_rules! trf {
    ($en:literal, $vi:literal $(, $arg:expr)* $(,)?) => {
        if $crate::lang::vietnamese() { format!($vi $(, $arg)*) } else { format!($en $(, $arg)*) }
    };
}
