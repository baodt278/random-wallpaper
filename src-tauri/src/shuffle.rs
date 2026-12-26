//! Changing pictures: a random one, or exactly the one asked for.

use crate::{
    config::{self, Config, PickFrom, State},
    lang::tr,
    library, online, platform, trf,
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

/// The groups to pick from. Each pick chooses a group first and then a picture in it.
fn groups(config: &Config, state: &mut State) -> Vec<Vec<String>> {
    let skipped: HashSet<&String> = config.skipped.iter().collect();
    let images = |folders: Vec<String>| -> Vec<String> {
        library::scan(&folders)
            .into_iter()
            .flat_map(|f| f.images)
            .map(|i| i.path)
            .filter(|p| !skipped.contains(p))
            .collect()
    };
    let local = images(config.local_folders());
    let mut web = images(online::enabled_folders(&config.sources));
    // Forget pictures that were deleted, or the list grows forever.
    let known: HashSet<&String> = local.iter().chain(&web).collect();
    state.seen.retain(|s| known.contains(s));
    if config.settings.delete_used {
        web = unused(web, state, local.is_empty());
    }
    choose(local, web, config.settings.pick_from)
}

/// Without the pictures that had their turn. When nothing would be left to pick from at all
/// (`is_only_side`), they stay: showing one again is better than an error.
fn unused(web: Vec<String>, state: &State, is_only_side: bool) -> Vec<String> {
    let had_turn = |p: &String| {
        state.seen.contains(p)
            || state.wallpaper.as_ref() == Some(p)
            || state.lock.as_ref() == Some(p)
    };
    if is_only_side && web.iter().all(had_turn) {
        return web;
    }
    web.into_iter().filter(|p| !had_turn(p)).collect()
}

/// Deletes the downloaded pictures that had their turn and are off the screen now.
fn discard_used(config: &Config, before: [Option<String>; 2], state: &mut State) {
    let own = config.local_folders();
    let had_turn: Vec<String> = state
        .seen
        .iter()
        .cloned()
        .chain(before.into_iter().flatten())
        .filter(|p| state.wallpaper.as_ref() != Some(p) && state.lock.as_ref() != Some(p))
        .filter(|p| !own.iter().any(|folder| Path::new(p).starts_with(folder)))
        .collect();
    for path in had_turn {
        // One that cannot be deleted now stays in `seen`, so the next change tries again.
        if let Some(key) = online::discard(Path::new(&path)) {
            state.seen.retain(|s| *s != path);
            if !state.used.contains(&key) {
                state.used.push(key);
            }
        }
    }
}

fn choose(local: Vec<String>, web: Vec<String>, from: PickFrom) -> Vec<Vec<String>> {
    match from {
        PickFrom::Mix => vec![local, web],
        // Nothing on the chosen side yet: use the other side for now, better than no change at all.
        PickFrom::Local if !local.is_empty() => vec![local],
        PickFrom::Web if !web.is_empty() => vec![web],
        _ => vec![local, web],
    }
}

/// Picks until a picture really opens, so that a broken file never leaves the screen black.
fn pick(groups: &mut Vec<Vec<String>>, state: &mut State) -> Result<String> {
    let current: Vec<String> = [&state.wallpaper, &state.lock]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    loop {
        groups.retain(|g| !g.is_empty());
        if groups.is_empty() {
            break;
        }
        let i = fastrand::usize(..groups.len());
        if let Some(path) = library::pick(&groups[i], &mut state.seen, &current) {
            if image::image_dimensions(&path).is_ok() {
                return Ok(path);
            }
            groups[i].retain(|p| *p != path);
        }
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

/// Saves the state after an error too, so that the window can later tell what happened at login.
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
    let before = [state.wallpaper.clone(), state.lock.clone()];
    let result = (|| {
        let mut pool = groups(&config, &mut state);
        let first = pick(&mut pool, &mut state)?;
        if target != Target::Both || config.settings.same_image {
            return apply(&first, target, &mut state);
        }
        let second = pick(&mut pool, &mut state)?;
        // When one picture fails the other one still changes.
        let wallpaper = apply(&first, Target::Wallpaper, &mut state);
        let lock = apply(&second, Target::Lock, &mut state);
        wallpaper.and(lock)
    })();
    if config.settings.delete_used && result.is_ok() {
        discard_used(&config, before, &mut state);
    }
    record(state, result)
}

pub fn exact(path: &str, target: Target) -> Result<State> {
    if !library::supported(Path::new(path)) || image::image_dimensions(path).is_err() {
        bail!(trf!(
            "Not a usable picture: {path}",
            "Ảnh không dùng được: {path}"
        ));
    }
    let mut state = config::load_state()?;
    let result = apply(path, target, &mut state);
    record(state, result)
}

/// Runs at login and does what the settings turn on.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixes_both_sides_evenly_and_falls_back() {
        let dir = tempfile::tempdir().unwrap();
        let make = |prefix: &str, n: usize| -> Vec<String> {
            (0..n)
                .map(|i| {
                    let path = dir.path().join(format!("{prefix}{i}.png"));
                    image::RgbImage::new(1, 1).save(&path).unwrap();
                    path.to_str().unwrap().to_string()
                })
                .collect()
        };
        let (local, web) = (make("local", 60), make("web", 3));
        let count_web = |from| {
            let mut groups = choose(local.clone(), web.clone(), from);
            let mut state = State::default();
            (0..400)
                .filter(|_| pick(&mut groups, &mut state).unwrap().contains("web"))
                .count()
        };
        // 3 web pictures still get about half of the picks, the 60 local ones do not crowd them out.
        let mixed = count_web(PickFrom::Mix);
        assert!((120..280).contains(&mixed), "{mixed}");
        assert_eq!(count_web(PickFrom::Local), 0);
        assert_eq!(count_web(PickFrom::Web), 400);
        assert_eq!(choose(local.clone(), vec![], PickFrom::Web)[0], local);
    }

    #[test]
    fn used_web_pictures_come_back_only_when_nothing_else_is_left() {
        let list =
            |names: &[&str]| -> Vec<String> { names.iter().map(|n| n.to_string()).collect() };
        let state = State {
            wallpaper: Some("a".into()),
            lock: Some("b".into()),
            seen: list(&["b", "c"]),
            ..State::default()
        };
        let web = list(&["a", "b", "c", "d"]);
        assert_eq!(unused(web.clone(), &state, false), ["d"]);
        assert_eq!(unused(web, &state, true), ["d"]);
        let old = list(&["a", "b", "c"]);
        assert!(unused(old.clone(), &state, false).is_empty());
        assert_eq!(unused(old.clone(), &state, true), old);
    }

    #[test]
    fn skips_broken_files_and_reports_an_empty_library() {
        let dir = tempfile::tempdir().unwrap();
        let bad = dir.path().join("bad.png");
        std::fs::write(&bad, "not a picture").unwrap();
        let mut groups = vec![vec![bad.to_str().unwrap().to_string()], vec![]];
        assert!(pick(&mut groups, &mut State::default()).is_err());
    }
}
