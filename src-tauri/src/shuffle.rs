//! Đổi ảnh: chọn ngẫu nhiên hoặc đặt đúng ảnh được chỉ định.

use crate::{
    config::{self, State},
    lang::tr,
    library, platform, trf,
};
use anyhow::{bail, Result};
use serde::Deserialize;
use std::{collections::HashSet, path::Path, time::SystemTime};

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Target {
    Wallpaper,
    Lock,
    Both,
}

/// Bốc ảnh cho tới khi được ảnh mở được, để file hỏng không làm màn hình đen.
fn pick(pool: &mut Vec<String>, state: &mut State) -> Result<String> {
    let current: Vec<String> = [&state.wallpaper, &state.lock]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    while let Some(path) = library::pick(pool, &mut state.seen, &current) {
        if image::image_dimensions(&path).is_ok() {
            return Ok(path);
        }
        pool.retain(|p| *p != path);
    }
    bail!(tr(
        "No usable pictures found. Add a folder with pictures.",
        "Không có ảnh nào dùng được. Hãy thêm một thư mục có ảnh."
    ))
}

fn apply(path: &str, target: Target, state: &mut State) -> Result<()> {
    if target != Target::Lock {
        platform::set_wallpaper(Path::new(path))?;
        state.wallpaper = Some(path.into());
    }
    if target != Target::Wallpaper {
        platform::set_lock(Path::new(path))?;
        state.lock = Some(path.into());
    }
    Ok(())
}

/// Ghi trạng thái cả khi lỗi, để cửa sổ báo lại được chuyện xảy ra lúc mở máy.
fn record(mut state: State, result: Result<()>) -> Result<State> {
    state.error = result.as_ref().err().map(|e| format!("{e:#}"));
    if result.is_ok() {
        state.changed_at = library::seconds(SystemTime::now());
    }
    config::save_state(&state)?;
    result.map(|_| state)
}

pub fn random(target: Target) -> Result<State> {
    let config = config::load()?;
    let mut state = config::load_state()?;
    let result = (|| {
        let skipped: HashSet<&String> = config.skipped.iter().collect();
        let mut pool: Vec<String> = library::scan(&config.folders())
            .into_iter()
            .flat_map(|f| f.images)
            .map(|i| i.path)
            .filter(|p| !skipped.contains(p))
            .collect();
        let first = pick(&mut pool, &mut state)?;
        if target != Target::Both || config.settings.same_image {
            return apply(&first, target, &mut state);
        }
        let second = pick(&mut pool, &mut state)?;
        // Một ảnh lỗi thì ảnh kia vẫn được đổi.
        let wallpaper = apply(&first, Target::Wallpaper, &mut state);
        let lock = apply(&second, Target::Lock, &mut state);
        wallpaper.and(lock)
    })();
    record(state, result)
}

pub fn exact(path: &str, target: Target) -> Result<State> {
    if !library::supported(Path::new(path)) || image::image_dimensions(path).is_err() {
        bail!(trf!("Not a usable picture: {path}", "Ảnh không dùng được: {path}"));
    }
    let mut state = config::load_state()?;
    let result = apply(path, target, &mut state);
    record(state, result)
}

/// Chạy lúc đăng nhập, theo đúng những gì được bật trong cài đặt.
pub fn at_login() -> Result<()> {
    let settings = config::load()?.settings;
    let target = match (settings.change_wallpaper, settings.change_lock) {
        (true, true) => Target::Both,
        (true, false) => Target::Wallpaper,
        (false, true) => Target::Lock,
        (false, false) => return Ok(()),
    };
    random(target).map(|_| ())
}
