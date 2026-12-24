//! Ảnh miễn phí trên mạng: các nguồn có sẵn và nguồn người dùng tự thêm.
//! Ảnh được tải sẵn về thư mục riêng của từng nguồn, việc đổi ảnh chỉ đọc từ đó nên không phải chờ mạng.

mod sources;

use crate::{
    config,
    lang::tr,
    library::{seconds, supported},
    trf,
};
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use sources::Found;
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, SystemTime},
};

/// Số ảnh giữ lại cho mỗi nguồn; nhiều hơn thì bỏ ảnh tải về lâu nhất.
const KEEP: usize = 30;
/// Số ảnh mới của mỗi nguồn trong một lần tải.
const BATCH: usize = 8;
/// Nguồn tự thêm có thể lẫn nhiều ảnh nhỏ, nên chỉ thử chừng này link mỗi lần.
const ATTEMPTS: usize = 24;
const MAX_SIZE: u64 = 60 * 1024 * 1024;
/// Mở máy nhiều lần trong ngày cũng chỉ tải lại sau chừng này giây.
const INTERVAL: u64 = 12 * 3600;

/// Một nguồn trong config.json. Nguồn có sẵn chỉ cần `id`, nguồn tự thêm có `url`.
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Entry {
    pub id: String,
    pub on: bool,
    pub topic: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Fetch {
    /// Lần tải thành công gần nhất, tính bằng giây từ 1970.
    at: u64,
    error: Option<String>,
    /// Chủ đề của các ảnh đang có.
    topic: String,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Status {
    sources: BTreeMap<String, Fetch>,
}

/// Một ảnh sẽ tải: tên file và địa chỉ.
#[derive(Debug, PartialEq, Clone)]
struct Item {
    name: String,
    url: String,
}

/// Dữ liệu từ ngoài không được quyền chọn nơi ghi file.
fn plain(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 120
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Nơi chứa thư mục của mọi nguồn.
pub fn base() -> Result<PathBuf> {
    Ok(dirs::data_local_dir()
        .context("no data directory")?
        .join("random-wallpaper"))
}

fn folder(id: &str) -> Result<PathBuf> {
    if !plain(id) {
        bail!("bad source id");
    }
    Ok(base()?.join(id))
}

/// Thư mục của những nguồn đang bật.
pub fn enabled_folders(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .filter(|e| e.on)
        .filter_map(|e| folder(&e.id).ok()?.to_str().map(String::from))
        .collect()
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
                "Could not reach {site}. Check the address and the network.",
                "Không kết nối được tới {site}. Kiểm tra địa chỉ và mạng."
            ))
        }
    }
}

fn body(response: ureq::Response) -> Result<Vec<u8>> {
    let mut data = vec![];
    response
        .into_reader()
        .take(MAX_SIZE + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 > MAX_SIZE {
        bail!(tr("The file is too large", "File quá lớn"));
    }
    Ok(data)
}

/// Đủ lớn và nằm ngang, không thì phóng ra cả màn hình sẽ vỡ hoặc bị cắt gần hết.
fn fits_screen(width: u64, height: u64) -> bool {
    let ratio = width as f64 / height.max(1) as f64;
    width >= 1280 && (1.2..=2.6).contains(&ratio) && width * height <= 150_000_000
}

fn save(data: &[u8], path: &Path) -> Result<()> {
    let (width, height) = image::ImageReader::new(Cursor::new(data))
        .with_guessed_format()?
        .into_dimensions()
        .context(tr("Not a picture", "File tải về không phải ảnh"))?;
    if !fits_screen(width.into(), height.into()) {
        bail!(tr(
            "The pictures are too small or not landscape",
            "Ảnh quá nhỏ hoặc không nằm ngang"
        ));
    }
    // File tạm có dấu chấm đầu tên nên không bị tính là ảnh khi đang tải dở.
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(data)?;
    tmp.persist(path)?;
    Ok(())
}

fn hash(value: impl Hash) -> String {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    format!("{:08x}", h.finish() as u32)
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

/// Ảnh đang làm hình nền hoặc ảnh khoá, xoá đi là màn hình trống.
fn in_use() -> Result<HashSet<PathBuf>> {
    let state = config::load_state()?;
    let used = [state.wallpaper, state.lock];
    Ok(used.into_iter().flatten().map(PathBuf::from).collect())
}

fn fetch(entry: &Entry, topic_changed: bool) -> Result<()> {
    let dir = folder(&entry.id)?;
    fs::create_dir_all(&dir)?;
    let agent = agent();
    let mut fresh = HashSet::new();
    let mut failed = None;
    match sources::find(&agent, entry)? {
        // Địa chỉ trả thẳng ra ảnh, thường mỗi lần một ảnh khác: hỏi tới khi gặp ảnh đã có.
        Found::Picture(mut data) => {
            for left in (0..BATCH).rev() {
                let path = dir.join(format!("{}.jpg", hash(&data)));
                if path.exists() {
                    break;
                }
                save(&data, &path)?;
                fresh.insert(path);
                if left > 0 {
                    data = body(agent.get(&entry.url).call().map_err(readable)?)?;
                }
            }
        }
        Found::Links(items) => {
            let new = items.iter().filter(|i| !dir.join(&i.name).exists());
            for item in new.take(ATTEMPTS) {
                if fresh.len() == BATCH {
                    break;
                }
                let path = dir.join(&item.name);
                let get = || save(&body(agent.get(&item.url).call().map_err(readable)?)?, &path);
                match get() {
                    Ok(()) => {
                        fresh.insert(path);
                    }
                    Err(e) => failed = Some(e),
                }
            }
        }
    }
    // Thiếu vài ảnh thì thôi, chỉ báo lỗi khi không tải được ảnh nào.
    if let (true, Some(e)) = (fresh.is_empty(), failed) {
        return Err(e);
    }
    let keep = if topic_changed { fresh.len() } else { KEEP };
    fresh.extend(in_use()?);
    prune(&dir, keep, &fresh)
}

static RUNNING: Mutex<()> = Mutex::new(());

pub fn status() -> Result<Status> {
    config::load_online()
}

/// Tải ảnh mới. `force`: tải kể cả khi vừa tải xong; `only`: chỉ một nguồn.
pub fn refresh(force: bool, only: Option<&str>) -> Result<Status> {
    let _one_at_a_time = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let entries = config::load()?.sources;
    let mut status = status()?;
    let now = seconds(SystemTime::now());
    let due: Vec<(&Entry, bool)> = entries
        .iter()
        .filter(|e| e.on && only.is_none_or(|id| id == e.id))
        .filter_map(|e| {
            let last = status.sources.get(&e.id).cloned().unwrap_or_default();
            let changed = last.at > 0 && last.topic != e.topic.trim();
            let due = force || changed || last.error.is_some() || now >= last.at + INTERVAL;
            due.then_some((e, changed))
        })
        .collect();
    // Mỗi nguồn một luồng, để trang chậm không bắt các trang khác chờ.
    let results: Vec<_> = std::thread::scope(|s| {
        let jobs: Vec<_> = due
            .iter()
            .map(|(entry, changed)| s.spawn(|| fetch(entry, *changed)))
            .collect();
        jobs.into_iter().map(|j| j.join()).collect()
    });
    for ((entry, _), result) in due.iter().zip(results) {
        let part = status.sources.entry(entry.id.clone()).or_default();
        match result.unwrap_or_else(|_| Err(anyhow!("download crashed"))) {
            Ok(()) => {
                *part = Fetch {
                    at: now,
                    error: None,
                    topic: entry.topic.trim().into(),
                }
            }
            Err(e) => part.error = Some(format!("{e:#}")),
        }
    }
    config::save_online(&status)?;
    Ok(status)
}

/// Xoá ảnh đã tải của một nguồn tự thêm.
pub fn remove(id: &str) -> Result<Status> {
    let _one_at_a_time = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let dir = folder(id)?;
    if dir.exists() {
        prune(&dir, 0, &in_use()?)?;
        // Còn ảnh đang dùng thì thư mục chưa trống, cứ để đó.
        let _ = fs::remove_dir(&dir);
    }
    let mut status = status()?;
    status.sources.remove(id);
    config::save_online(&status)?;
    Ok(status)
}

/// Lúc mới đăng nhập mạng thường chưa sẵn sàng, nên lỗi thì chờ rồi thử lại vài lần.
pub fn at_login() -> Result<()> {
    for wait in [5, 20, 60, 180] {
        let status = refresh(false, None)?;
        let failed = config::load()?
            .sources
            .iter()
            .filter(|e| e.on)
            .any(|e| status.sources.get(&e.id).is_some_and(|f| f.error.is_some()));
        if !failed {
            return Ok(());
        }
        std::thread::sleep(Duration::from_secs(wait));
    }
    refresh(false, None).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn source_ids_cannot_leave_the_folder() {
        assert!(folder("custom-1a2b").is_ok());
        for bad in ["", "..", "../x", "a/b", "a\\b", "C:"] {
            assert!(folder(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn keeps_only_pictures_that_fit_a_screen() {
        assert!(fits_screen(1920, 1080) && fits_screen(3000, 2000));
        assert!(!fits_screen(640, 360) && !fits_screen(2000, 3000) && !fits_screen(9000, 2000));
        assert!(!fits_screen(1920, 0));
    }
}
