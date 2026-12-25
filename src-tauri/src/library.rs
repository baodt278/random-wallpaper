//! Finds the pictures in folders and picks one at random.

use crate::platform::FORMATS;
use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Serialize)]
pub struct Image {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified: u64,
}

#[derive(Serialize)]
pub struct Folder {
    pub path: String,
    pub exists: bool,
    pub images: Vec<Image>,
}

pub fn supported(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| FORMATS.contains(&e.to_ascii_lowercase().as_str()))
}

pub fn seconds(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Subfolders count too. Hidden entries, links to other folders and files that cannot be read are skipped.
fn walk(dir: &Path, out: &mut Vec<Image>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&path, out);
        } else if supported(&path) {
            let (Some(text), Ok(meta)) = (path.to_str(), fs::metadata(&path)) else {
                continue;
            };
            if meta.is_file() && meta.len() > 0 {
                out.push(Image {
                    path: text.into(),
                    name,
                    size: meta.len(),
                    modified: meta.modified().map_or(0, seconds),
                });
            }
        }
    }
}

pub fn scan(folders: &[String]) -> Vec<Folder> {
    // With folders inside each other a picture counts once, for the folder that comes first.
    let mut taken = HashSet::new();
    folders
        .iter()
        .map(|f| {
            let mut images = vec![];
            walk(Path::new(f), &mut images);
            images.retain(|i| taken.insert(i.path.clone()));
            images.sort_by_cached_key(|i| i.name.to_lowercase());
            Folder {
                path: f.clone(),
                exists: Path::new(f).is_dir(),
                images,
            }
        })
        .collect()
}

/// Picks a picture of `pool` that was not used in this round. When all are used, `pool` starts a new round
/// and avoids repeating the current picture right away.
pub fn pick(pool: &[String], seen: &mut Vec<String>, current: &[String]) -> Option<String> {
    let used: HashSet<&String> = seen.iter().collect();
    let mut fresh: Vec<&String> = pool.iter().filter(|p| !used.contains(p)).collect();
    if fresh.is_empty() {
        fresh = pool.iter().filter(|p| !current.contains(p)).collect();
        if fresh.is_empty() {
            fresh = pool.iter().collect();
        }
        // Clear only what belongs to `pool`: local pictures and web pictures have separate rounds.
        let round: HashSet<&String> = pool.iter().collect();
        seen.retain(|s| !round.contains(s));
    }
    let chosen = (!fresh.is_empty()).then(|| fresh[fastrand::usize(..fresh.len())].clone())?;
    seen.push(chosen.clone());
    Some(chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("{i}.jpg")).collect()
    }

    #[test]
    fn shows_every_image_before_repeating() {
        let pool = names(20);
        let mut seen = vec![];
        for _ in 0..5 {
            let round: HashSet<_> = pool
                .iter()
                .map(|_| pick(&pool, &mut seen, &[]).unwrap())
                .collect();
            assert_eq!(round.len(), 20);
        }
    }

    #[test]
    fn a_new_round_does_not_start_with_the_current_image() {
        let pool = names(2);
        for _ in 0..50 {
            let mut seen = pool.clone();
            let current = ["0.jpg".to_string()];
            assert_eq!(pick(&pool, &mut seen, &current).unwrap(), "1.jpg");
        }
    }

    #[test]
    fn handles_tiny_and_changed_libraries() {
        assert_eq!(pick(&[], &mut vec![], &[]), None);
        let one = names(1);
        let mut seen = vec!["other.jpg".to_string()];
        for _ in 0..3 {
            assert_eq!(pick(&one, &mut seen, &one).unwrap(), "0.jpg");
        }
        assert_eq!(seen, ["other.jpg", "0.jpg"]);
    }

    #[test]
    fn scans_subfolders_once_and_skips_other_files() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        fs::create_dir(&sub).unwrap();
        fs::create_dir(dir.path().join(".hidden")).unwrap();
        for f in ["b.JPG", "a.png", "notes.txt", ".hidden/x.jpg", "sub/c.jpeg"] {
            fs::write(dir.path().join(f), "x").unwrap();
        }
        fs::write(dir.path().join("empty.jpg"), "").unwrap();
        let text = |p: &Path| p.to_str().unwrap().to_string();
        let found = scan(&[text(dir.path()), text(&sub), "/no/such/folder".into()]);
        let list =
            |i: usize| -> Vec<_> { found[i].images.iter().map(|x| x.name.as_str()).collect() };
        assert_eq!(list(0), ["a.png", "b.JPG", "c.jpeg"]);
        assert!(list(1).is_empty() && found[1].exists);
        assert!(!found[2].exists);
    }
}
