//! Ảnh miễn phí trên mạng: Bing (ảnh trong ngày) và Wallhaven.
//! Ảnh được tải sẵn về một thư mục riêng, việc đổi ảnh chỉ đọc từ đó nên không phải chờ mạng.

use crate::{
    config::{self, Settings},
    lang::tr,
    library::{seconds, supported},
    trf,
};
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashSet,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, SystemTime},
};

/// Số ảnh giữ lại cho mỗi nguồn; nhiều hơn thì bỏ ảnh tải về lâu nhất.
const KEEP: usize = 40;
/// Số ảnh Wallhaven tải mỗi lần.
const BATCH: usize = 10;
const MAX_SIZE: u64 = 60 * 1024 * 1024;
/// Mở máy nhiều lần trong ngày cũng chỉ tải một lần.
const INTERVAL: u64 = 12 * 3600;

const BING: &str = "https://www.bing.com";
const WALLHAVEN: &str = "https://wallhaven.cc/api/v1/search";
const WALLHAVEN_FILES: &str = "https://w.wallhaven.cc/full/";

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Bing,
    Wallhaven,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Fetch {
    /// Lần tải thành công gần nhất, tính bằng giây từ 1970.
    at: u64,
    error: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Status {
    bing: Fetch,
    wallhaven: Fetch,
    /// Chủ đề của các ảnh Wallhaven đang có.
    topic: String,
}

#[derive(Serialize)]
pub struct Folders {
    bing: String,
    wallhaven: String,
}

/// Một ảnh sẽ tải: tên file và địa chỉ.
#[derive(Debug, PartialEq)]
struct Item {
    name: String,
    url: String,
}

fn folder(source: Source) -> Result<PathBuf> {
    Ok(dirs::data_local_dir()
        .context("no data directory")?
        .join("random-wallpaper")
        .join(match source {
            Source::Bing => "bing",
            Source::Wallhaven => "wallhaven",
        }))
}

pub fn folders() -> Folders {
    let text = |s| folder(s).map_or(String::new(), |p| p.to_string_lossy().into_owned());
    Folders {
        bing: text(Source::Bing),
        wallhaven: text(Source::Wallhaven),
    }
}

/// Thư mục của những nguồn đang bật.
pub fn enabled_folders(settings: &Settings) -> Vec<String> {
    let all = folders();
    [
        (settings.bing, all.bing),
        (settings.wallhaven, all.wallhaven),
    ]
    .into_iter()
    .filter_map(|(on, path)| on.then_some(path))
    .collect()
}

pub fn status() -> Result<Status> {
    config::load_online()
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(120))
        .user_agent("random-wallpaper")
        .build()
}

/// Lỗi gốc in cả địa chỉ dài, người dùng chỉ cần biết trang nào và vì sao.
fn readable(e: ureq::Error) -> anyhow::Error {
    let host = |url: &str| url.split('/').nth(2).unwrap_or(url).to_string();
    match e {
        ureq::Error::Status(code, r) => {
            let site = host(r.get_url());
            anyhow!(trf!(
                "{site} answered with error {code}",
                "{site} báo lỗi {code}"
            ))
        }
        ureq::Error::Transport(t) => {
            let site = t.url().map_or(String::new(), |u| host(u.as_str()));
            anyhow!(trf!(
                "Could not reach {site}. Check the network.",
                "Không kết nối được tới {site}. Kiểm tra mạng."
            ))
        }
    }
}

/// Dữ liệu trên mạng không được quyền chọn nơi ghi file: tên chỉ gồm chữ, số, `-`, `_`.
fn plain(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 120
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Ảnh cũ trước, mới sau, để thứ tự tải cũng là thứ tự thời gian.
fn bing_items(reply: &Value) -> Vec<Item> {
    let images = reply["images"].as_array().into_iter().flatten().rev();
    images
        .filter_map(|i| {
            let id = i["urlbase"].as_str()?.strip_prefix("/th?id=OHR.")?;
            let date = i["startdate"].as_str().filter(|d| d.len() == 8)?;
            if !plain(id) || !date.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let title = id.split('_').next()?;
            let (y, m, d) = (&date[..4], &date[4..6], &date[6..]);
            Some(Item {
                name: format!("{y}-{m}-{d} {title}.jpg"),
                url: format!("{BING}/th?id=OHR.{id}_UHD.jpg"),
            })
        })
        .collect()
}

fn wallhaven_items(reply: &Value) -> Vec<Item> {
    let images = reply["data"].as_array().into_iter().flatten();
    images
        .filter_map(|i| {
            let url = i["path"].as_str()?;
            let (group, name) = url.strip_prefix(WALLHAVEN_FILES)?.split_once('/')?;
            let stem = name.rsplit_once('.')?.0;
            let ok = i["purity"] == "sfw"
                && plain(group)
                && plain(stem)
                && supported(Path::new(name))
                && i["file_size"].as_u64().is_some_and(|s| s <= MAX_SIZE);
            ok.then(|| Item {
                name: name.into(),
                url: url.into(),
            })
        })
        .collect()
}

fn list(source: Source, topic: &str) -> Result<Vec<Item>> {
    let request = match source {
        Source::Bing => agent()
            .get(&format!("{BING}/HPImageArchive.aspx"))
            .query("format", "js")
            .query("idx", "0")
            .query("n", "8")
            .query("mkt", "en-US"),
        // categories=100: chỉ ảnh chung, không anime, không ảnh người. purity=100: chỉ ảnh an toàn.
        Source::Wallhaven => agent()
            .get(WALLHAVEN)
            .query("categories", "100")
            .query("purity", "100")
            .query("sorting", "random")
            .query("atleast", "1920x1080")
            .query("ratios", "16x9,16x10")
            .query("q", topic),
    };
    let text = request.call().map_err(readable)?.into_string()?;
    let reply = serde_json::from_str(&text).context(tr(
        "The site sent an unexpected reply",
        "Trang web trả về dữ liệu lạ",
    ))?;
    let items = match source {
        Source::Bing => bing_items(&reply),
        Source::Wallhaven => wallhaven_items(&reply),
    };
    if items.is_empty() {
        bail!(tr(
            "No pictures found. Try another topic, in English.",
            "Không tìm thấy ảnh nào. Thử chủ đề khác, bằng tiếng Anh."
        ));
    }
    Ok(items)
}

fn download(item: &Item, dir: &Path) -> Result<()> {
    let mut data = vec![];
    agent()
        .get(&item.url)
        .call()
        .map_err(readable)?
        .into_reader()
        .take(MAX_SIZE)
        .read_to_end(&mut data)?;
    image::ImageReader::new(std::io::Cursor::new(&data))
        .with_guessed_format()?
        .into_dimensions()
        .context(tr("Not a picture", "File tải về không phải ảnh"))?;
    // File tạm có dấu chấm đầu tên nên không bị tính là ảnh khi đang tải dở.
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(&data)?;
    tmp.persist(dir.join(&item.name))?;
    Ok(())
}

/// Bỏ ảnh cũ nhất cho tới khi còn `keep` ảnh. Không đụng tới ảnh trong `protect`.
fn prune(dir: &Path, keep: usize, protect: &HashSet<PathBuf>) -> Result<()> {
    let mut files: Vec<(SystemTime, PathBuf)> = fs::read_dir(dir)?
        .flatten()
        .filter(|e| supported(&e.path()))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    files.sort();
    let extra = files.len().saturating_sub(keep);
    for (_, path) in files.iter().filter(|(_, p)| !protect.contains(p)).take(extra) {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn fetch(source: Source, topic: &str, topic_changed: bool) -> Result<()> {
    let dir = folder(source)?;
    fs::create_dir_all(&dir)?;
    let mut items = list(source, topic)?;
    items.retain(|i| !dir.join(&i.name).exists());
    if source == Source::Wallhaven {
        items.truncate(BATCH);
    }
    let mut fresh = HashSet::new();
    let mut failed = None;
    for item in &items {
        match download(item, &dir) {
            Ok(()) => {
                fresh.insert(dir.join(&item.name));
            }
            Err(e) => failed = Some(e),
        }
    }
    // Thiếu vài ảnh thì thôi, chỉ báo lỗi khi không tải được ảnh nào.
    if let (true, Some(e)) = (fresh.is_empty(), failed) {
        return Err(e);
    }
    let state = config::load_state()?;
    let keep = if topic_changed { fresh.len() } else { KEEP };
    let mut protect = fresh;
    protect.extend([state.wallpaper, state.lock].into_iter().flatten().map(PathBuf::from));
    prune(&dir, keep, &protect)
}

static RUNNING: Mutex<()> = Mutex::new(());

/// Tải ảnh mới cho các nguồn đang bật. `force`: tải kể cả khi vừa tải xong.
pub fn refresh(force: bool) -> Result<Status> {
    let _one_at_a_time = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let settings = config::load()?.settings;
    let topic = settings.wallhaven_topic.trim();
    let mut status = status()?;
    for (source, on) in [
        (Source::Bing, settings.bing),
        (Source::Wallhaven, settings.wallhaven),
    ] {
        let changed = source == Source::Wallhaven && topic != status.topic;
        let part = match source {
            Source::Bing => &mut status.bing,
            Source::Wallhaven => &mut status.wallhaven,
        };
        let now = seconds(SystemTime::now());
        let due = force || changed || part.error.is_some() || now >= part.at + INTERVAL;
        if !on || !due {
            continue;
        }
        match fetch(source, topic, changed) {
            Ok(()) => {
                *part = Fetch {
                    at: now,
                    error: None,
                };
                if source == Source::Wallhaven {
                    status.topic = topic.into();
                }
            }
            Err(e) => part.error = Some(format!("{e:#}")),
        }
    }
    config::save_online(&status)?;
    Ok(status)
}

/// Lúc mới đăng nhập mạng thường chưa sẵn sàng, nên lỗi thì chờ rồi thử lại vài lần.
pub fn at_login() -> Result<()> {
    for wait in [5, 20, 60, 180] {
        let status = refresh(false)?;
        let settings = config::load()?.settings;
        let failed = (settings.bing && status.bing.error.is_some())
            || (settings.wallhaven && status.wallhaven.error.is_some());
        if !failed {
            return Ok(());
        }
        std::thread::sleep(Duration::from_secs(wait));
    }
    refresh(false).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_bing_and_rejects_strange_names() {
        let image = |base: &str, date: &str| json!({ "urlbase": base, "startdate": date });
        let reply = json!({ "images": [
            image("/th?id=OHR.SantaStockings_EN-US637", "20261224"),
            image("/th?id=OHR.Hamnoy_EN-US317", "20261220"),
            image("/th?id=OHR.../../evil", "20261220"),
            image("https://evil.example/x", "20261220"),
            image("/th?id=OHR.Bad_EN-US1", "../../.."),
        ]});
        let items = bing_items(&reply);
        let names: Vec<_> = items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["2026-12-20 Hamnoy.jpg", "2026-12-24 SantaStockings.jpg"]);
        assert_eq!(items[0].url, "https://www.bing.com/th?id=OHR.Hamnoy_EN-US317_UHD.jpg");
        assert!(bing_items(&json!({})).is_empty());
    }

    #[test]
    fn reads_wallhaven_and_rejects_unsafe_items() {
        let image = |path: &str, purity: &str, size: u64| json!({ "path": path, "purity": purity, "file_size": size });
        let good = "https://w.wallhaven.cc/full/4l/wallhaven-4lwpxy.jpg";
        let reply = json!({ "data": [
            image(good, "sfw", 1000),
            image(good, "sketchy", 1000),
            image(good, "sfw", MAX_SIZE + 1),
            image("https://evil.example/full/4l/a.jpg", "sfw", 1000),
            image("https://w.wallhaven.cc/full/4l/../../a.jpg", "sfw", 1000),
            image("https://w.wallhaven.cc/full/4l/a.exe", "sfw", 1000),
        ]});
        let expected = Item { name: "wallhaven-4lwpxy.jpg".into(), url: good.into() };
        assert_eq!(wallhaven_items(&reply), [expected]);
    }

    #[test]
    fn prunes_the_oldest_but_never_protected_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = |n: u64| dir.path().join(format!("{n}.jpg"));
        for n in 0..6 {
            let file = fs::File::create(path(n)).unwrap();
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1000 + n);
            file.set_modified(time).unwrap();
        }
        fs::write(dir.path().join("notes.txt"), "x").unwrap();
        prune(dir.path(), 3, &HashSet::from([path(0)])).unwrap();
        let left: Vec<u64> = (0..6).filter(|n| path(*n).exists()).collect();
        assert_eq!(left, [0, 4, 5]);
        assert!(dir.path().join("notes.txt").exists());
    }
}
