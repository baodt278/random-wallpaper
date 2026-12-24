//! Ảnh miễn phí trên mạng: các nguồn có sẵn và nguồn người dùng tự thêm.
//! Ảnh được tải sẵn về thư mục riêng của từng nguồn, việc đổi ảnh chỉ đọc từ đó nên không phải chờ mạng.

mod sources;

use crate::{
    config::{self, Refresh},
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
    time::{Duration, SystemTime},
};

/// Số ảnh giữ lại cho mỗi nguồn; nhiều hơn thì bỏ ảnh tải về lâu nhất.
const KEEP: usize = 30;
/// Số ảnh mới của mỗi nguồn trong một lần tải.
const BATCH: usize = 8;
/// Nguồn tự thêm có thể lẫn nhiều ảnh nhỏ, nên chỉ thử chừng này link mỗi lần.
const ATTEMPTS: usize = 24;
const MAX_SIZE: u64 = 60 * 1024 * 1024;
/// Mỗi ngày một lần. Để 20 giờ chứ không phải 24, vì bộ hẹn giờ gọi mỗi 3 giờ một lần:
/// như vậy lần tải không bị trôi muộn dần qua từng ngày.
const INTERVAL: u64 = 20 * 3600;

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

/// Tiến độ tải của một nguồn, gửi ra giao diện.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Progress {
    id: String,
    done: usize,
    total: usize,
    percent: u8,
}

/// Nơi nhận tiến độ. Lúc chạy ngầm không có ai xem thì dùng `&|_| ()`.
pub type Report<'a> = &'a (dyn Fn(Progress) + Sync);

/// Đếm ảnh đã xong cộng với phần đã nhận của ảnh đang tải. Chỉ báo khi con số tăng.
struct Meter<'a> {
    id: &'a str,
    report: Report<'a>,
    total: usize,
    done: usize,
    percent: Option<u8>,
}

impl<'a> Meter<'a> {
    fn new(id: &'a str, total: usize, report: Report<'a>) -> Self {
        let mut meter = Self {
            id,
            report,
            total: total.max(1),
            done: 0,
            percent: None,
        };
        meter.show(0.0);
        meter
    }

    /// `part`: phần đã nhận của ảnh đang tải, từ 0 đến 1.
    fn show(&mut self, part: f64) {
        let percent = ((self.done as f64 + part) * 100.0 / self.total as f64).min(100.0) as u8;
        // Ảnh hỏng bị bỏ giữa chừng thì con số đứng yên, không tụt lại.
        if self.percent.is_some_and(|p| percent <= p) {
            return;
        }
        self.percent = Some(percent);
        (self.report)(Progress {
            id: self.id.into(),
            done: self.done,
            total: self.total,
            percent,
        });
    }

    fn finish_one(&mut self) {
        self.done += 1;
        self.percent = None;
        self.show(0.0);
    }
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
    read(response, &mut |_| ())
}

/// Nhận dữ liệu và báo phần đã nhận, từ 0 đến 1. Trang không cho biết độ dài thì không báo.
fn read(response: ureq::Response, part: &mut dyn FnMut(f64)) -> Result<Vec<u8>> {
    let length: Option<f64> = response
        .header("Content-Length")
        .and_then(|l| l.parse().ok())
        .filter(|l| *l > 0.0);
    let mut reader = response.into_reader();
    let mut data = vec![];
    let mut chunk = vec![0; 64 * 1024];
    loop {
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            return Ok(data);
        }
        data.extend_from_slice(&chunk[..n]);
        if data.len() as u64 > MAX_SIZE {
            bail!(tr("The file is too large", "File quá lớn"));
        }
        if let Some(length) = length {
            part((data.len() as f64 / length).min(1.0));
        }
    }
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

fn fetch(entry: &Entry, topic_changed: bool, report: Report) -> Result<()> {
    let dir = folder(&entry.id)?;
    fs::create_dir_all(&dir)?;
    let agent = agent();
    let mut fresh = HashSet::new();
    let mut failed = None;
    match sources::find(&agent, entry)? {
        // Địa chỉ trả thẳng ra ảnh, thường mỗi lần một ảnh khác: hỏi tới khi gặp ảnh đã có.
        Found::Picture(mut data) => {
            let mut meter = Meter::new(&entry.id, BATCH, report);
            for left in (0..BATCH).rev() {
                let path = dir.join(format!("{}.jpg", hash(&data)));
                if path.exists() {
                    break;
                }
                save(&data, &path)?;
                fresh.insert(path);
                meter.finish_one();
                if left > 0 {
                    let response = agent.get(&entry.url).call().map_err(readable)?;
                    data = read(response, &mut |p| meter.show(p))?;
                }
            }
        }
        Found::Links(items) => {
            let new: Vec<&Item> = items
                .iter()
                .filter(|i| !dir.join(&i.name).exists())
                .take(ATTEMPTS)
                .collect();
            let mut meter = Meter::new(&entry.id, new.len().min(BATCH), report);
            for item in new {
                if fresh.len() == BATCH {
                    break;
                }
                let path = dir.join(&item.name);
                let mut get = || {
                    let response = agent.get(&item.url).call().map_err(readable)?;
                    save(&read(response, &mut |p| meter.show(p))?, &path)
                };
                match get() {
                    Ok(()) => {
                        fresh.insert(path);
                        meter.finish_one();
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

/// Cửa sổ, lần đăng nhập và bộ hẹn giờ là các tiến trình khác nhau; ai đến sau thì chờ.
/// Khoá tự nhả khi giá trị trả về bị huỷ, kể cả khi tiến trình bị tắt ngang.
fn one_at_a_time() -> Result<fs::File> {
    let base = base()?;
    fs::create_dir_all(&base)?;
    let file = fs::File::create(base.join(".lock"))?;
    file.lock()?;
    Ok(file)
}

pub fn status() -> Result<Status> {
    config::load_online()
}

/// Tải ảnh mới. `force`: tải kể cả khi vừa tải xong; `only`: chỉ một nguồn.
pub fn refresh(force: bool, only: Option<&str>, report: Report) -> Result<Status> {
    let _lock = one_at_a_time()?;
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
            .map(|(entry, changed)| s.spawn(|| fetch(entry, *changed, report)))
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
    let _lock = one_at_a_time()?;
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

/// Tự tải khi không có cửa sổ: lúc đăng nhập (`login`) và mỗi vài giờ bởi bộ hẹn giờ.
/// Lúc mới mở máy mạng thường chưa sẵn sàng, nên lỗi thì chờ rồi thử lại vài lần.
pub fn automatic(login: bool) -> Result<()> {
    let mut force = match config::load()?.settings.refresh {
        Refresh::Daily => false,
        Refresh::Login if login => true,
        _ => return Ok(()),
    };
    for wait in [5, 20, 60, 180] {
        let status = refresh(force, None, &|_| ())?;
        // Các lần sau chỉ tải lại nguồn bị lỗi.
        force = false;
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
    refresh(false, None, &|_| ()).map(|_| ())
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
    fn progress_only_goes_up_and_ends_at_100() {
        let seen = std::sync::Mutex::new(vec![]);
        let report = |p: Progress| seen.lock().unwrap().push((p.done, p.percent));
        let mut meter = Meter::new("x", 2, &report);
        meter.show(0.5);
        meter.show(0.1); // ảnh hỏng, tải ảnh khác từ đầu
        meter.finish_one();
        meter.show(0.5);
        meter.finish_one();
        assert_eq!(
            *seen.lock().unwrap(),
            [(0, 0), (0, 25), (1, 50), (1, 75), (2, 100)]
        );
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
