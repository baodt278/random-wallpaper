//! The language of the messages sent to the window. English unless the window says otherwise.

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

/// Like `format!`, with both sentences. Variables go straight into the text: `{path}`.
#[macro_export]
macro_rules! trf {
    ($en:literal, $vi:literal $(, $arg:expr)* $(,)?) => {
        if $crate::lang::vietnamese() { format!($vi $(, $arg)*) } else { format!($en $(, $arg)*) }
    };
}
