//! Cài đặt do giao diện ghi (config.json) và trạng thái do phần đổi ảnh ghi (state.json).
//! Tách hai file để lần đổi lúc mở máy không đè lên cài đặt đang sửa.

use crate::lang::tr;
use anyhow::{anyhow, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs, io::Write, path::PathBuf};

/// Phần của config.json mà việc đổi ảnh cần tới.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Config {
    /// None: chưa từng lưu, dùng thư mục ảnh có sẵn của hệ điều hành.
    folders: Option<Vec<String>>,
    pub skipped: Vec<String>,
    /// Nguồn trên mạng: tắt cho tới khi người dùng bật.
    pub sources: Vec<crate::online::Entry>,
    pub settings: Settings,
}

/// Bốc ảnh từ đâu khi có nguồn trên mạng đang bật.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum PickFrom {
    /// Mỗi lần bốc, ảnh trên máy và ảnh từ mạng có cơ hội ngang nhau, dù bên nào nhiều ảnh hơn.
    Mix,
    Local,
    Web,
}

/// Khi nào tự tải ảnh mới. Nút tải trong ứng dụng thì lúc nào cũng dùng được.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Refresh {
    /// Mỗi ngày một lần, nhờ bộ hẹn giờ của hệ điều hành.
    Daily,
    /// Mỗi lần đăng nhập.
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
    /// Lần đổi gần nhất, tính bằng giây từ 1970.
    pub changed_at: u64,
    /// Lỗi của lần đổi gần nhất. Lúc mở máy không có cửa sổ nào để báo, nên ghi lại cho lần mở sau.
    pub error: Option<String>,
    /// Ảnh đã dùng trong lượt này; hết lượt mới lặp lại.
    pub seen: Vec<String>,
}

fn path(name: &str) -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .ok_or_else(|| {
            anyhow!(tr(
                "Config directory not found",
                "Không tìm thấy thư mục cấu hình"
            ))
        })?
        .join("random-wallpaper");
    fs::create_dir_all(&dir)?;
    Ok(dir.join(name))
}

/// None nếu chưa có file. File hỏng được đổi tên giữ lại chứ không ghi đè.
fn read<T: DeserializeOwned>(name: &str) -> Result<Option<T>> {
    let path = path(name)?;
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    match serde_json::from_str(&text) {
        Ok(v) => Ok(Some(v)),
        Err(_) => {
            fs::rename(&path, path.with_extension("json.broken"))?;
            Ok(None)
        }
    }
}

fn write(name: &str, value: &impl Serialize) -> Result<()> {
    let path = path(name)?;
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(serde_json::to_string_pretty(value)?.as_bytes())?;
    tmp.persist(&path).context(tr(
        "Could not write the config file",
        "Không ghi được file cấu hình",
    ))?;
    Ok(())
}

pub fn load_raw() -> Result<Value> {
    Ok(read("config.json")?.unwrap_or_else(|| json!({})))
}

pub fn save_raw(config: &Value) -> Result<()> {
    write("config.json", config)
}

pub fn load() -> Result<Config> {
    Ok(read("config.json")?.unwrap_or_default())
}

pub fn load_state() -> Result<State> {
    Ok(read("state.json")?.unwrap_or_default())
}

pub fn save_state(state: &State) -> Result<()> {
    write("state.json", state)
}

pub fn load_online() -> Result<crate::online::Status> {
    Ok(read("online.json")?.unwrap_or_default())
}

pub fn save_online(status: &crate::online::Status) -> Result<()> {
    write("online.json", status)
}
