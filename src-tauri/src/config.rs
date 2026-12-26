//! The settings, written by the window (config.json), and the state, written by the picture changer (state.json).
//! Two files, so that a change at login never overwrites settings that are being edited.

use crate::{app, lang::tr};
use anyhow::{anyhow, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

/// The part of config.json that changing pictures needs.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Config {
    /// None: never saved, use the pictures that come with the operating system.
    folders: Option<Vec<String>>,
    pub skipped: Vec<String>,
    /// Sources on the web: off until the person turns them on.
    pub sources: Vec<crate::online::Entry>,
    pub settings: Settings,
}

/// Where to pick from when a source on the web is on.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum PickFrom {
    /// Each pick gives local and web pictures equal chances, whichever side has more.
    Mix,
    Local,
    Web,
}

/// When to download new pictures by itself. The download button in the app always works.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Refresh {
    /// Once a day, by the timer of the operating system.
    Daily,
    /// At every login.
    Login,
    Manual,
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub lang: String,
    pub change_wallpaper: bool,
    pub change_lock: bool,
    pub same_image: bool,
    pub pick_from: PickFrom,
    pub refresh: Refresh,
    /// How many downloaded pictures each source keeps.
    pub keep_per_source: usize,
    /// Delete a downloaded picture once another one takes its place, and never download it again.
    pub delete_used: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: "en".into(),
            change_wallpaper: true,
            change_lock: true,
            same_image: false,
            pick_from: PickFrom::Mix,
            refresh: Refresh::Daily,
            keep_per_source: 30,
            delete_used: false,
        }
    }
}

impl Config {
    pub fn local_folders(&self) -> Vec<String> {
        self.folders
            .clone()
            .unwrap_or_else(crate::platform::default_folders)
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default, rename_all = "camelCase")]
pub struct State {
    pub wallpaper: Option<String>,
    pub lock: Option<String>,
    /// The last change, in seconds since 1970.
    pub changed_at: u64,
    /// The error of the last change. At login no window is there to show it, so it is kept for the next time one opens.
    pub error: Option<String>,
    /// Pictures used in this round. Nothing repeats before the round is over.
    pub seen: Vec<String>,
    /// Downloaded pictures that were deleted after their turn, as `source/file name`.
    pub used: Vec<String>,
}

fn path(name: &str) -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .ok_or_else(|| {
            anyhow!(tr(
                "Config directory not found",
                "Không tìm thấy thư mục cấu hình"
            ))
        })?
        .join(app::ID);
    fs::create_dir_all(&dir)?;
    Ok(dir.join(name))
}

/// None when the file does not exist yet. A broken file is renamed and kept, never overwritten.
fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    match serde_json::from_str(&text) {
        Ok(v) => Ok(Some(v)),
        Err(_) => {
            fs::rename(path, path.with_extension("json.broken"))?;
            Ok(None)
        }
    }
}

/// Written next to the old file and then swapped in, so a power cut leaves the old or the new one, never half.
fn write(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(serde_json::to_string_pretty(value)?.as_bytes())?;
    tmp.persist(path).context(tr(
        "Could not write the config file",
        "Không ghi được file cấu hình",
    ))?;
    Ok(())
}

pub fn load_raw() -> Result<Value> {
    Ok(read(&path("config.json")?)?.unwrap_or_else(|| json!({})))
}

pub fn save_raw(config: &Value) -> Result<()> {
    write(&path("config.json")?, config)
}

pub fn load() -> Result<Config> {
    Ok(read(&path("config.json")?)?.unwrap_or_default())
}

pub fn load_state() -> Result<State> {
    Ok(read(&path("state.json")?)?.unwrap_or_default())
}

pub fn save_state(state: &State) -> Result<()> {
    write(&path("state.json")?, state)
}

pub fn load_online() -> Result<crate::online::Status> {
    Ok(read(&path("online.json")?)?.unwrap_or_default())
}

pub fn save_online(status: &crate::online::Status) -> Result<()> {
    write(&path("online.json")?, status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_was_saved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        assert_eq!(read::<Value>(&path).unwrap(), None);
        write(&path, &json!({ "lang": "vi" })).unwrap();
        write(&path, &json!({ "lang": "en" })).unwrap();
        assert_eq!(read(&path).unwrap(), Some(json!({ "lang": "en" })));
    }

    #[test]
    fn keeps_a_broken_file_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, "{ half").unwrap();
        assert_eq!(read::<Value>(&path).unwrap(), None);
        let kept = fs::read_to_string(dir.path().join("config.json.broken")).unwrap();
        assert_eq!(kept, "{ half");
    }

    #[test]
    fn settings_of_an_older_version_still_work() {
        let old = json!({
            "folders": ["/a"],
            "settings": { "lang": "vi", "changeLock": false, "bing": true }
        });
        let config: Config = serde_json::from_value(old).unwrap();
        assert_eq!(config.local_folders(), ["/a"]);
        let s = &config.settings;
        assert!(s.lang == "vi" && s.change_wallpaper && !s.change_lock && !s.same_image);
        assert!(s.pick_from == PickFrom::Mix && s.refresh == Refresh::Daily);
        // An update must not delete pictures that the old version kept.
        assert!(s.keep_per_source == 30 && !s.delete_used);
        assert!(config.sources.is_empty());
    }
}
