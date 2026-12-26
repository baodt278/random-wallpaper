//! Free pictures from the web: the built-in sources and the ones people add.
//! Pictures are downloaded ahead of time into a folder for each source. Changing pictures only reads from there and never waits for the network.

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
    path::{Component, Path, PathBuf},
    time::{Duration, SystemTime},
};

/// New pictures of each source in one download, at most.
const BATCH: usize = 8;
/// A source somebody added can hold many small pictures, so only this many links are tried each time.
const ATTEMPTS: usize = 24;
const MAX_SIZE: u64 = 60 * 1024 * 1024;
/// Once a day. 20 hours, not 24, because the timer calls every 3 hours:
/// this way the download does not drift later and later from day to day.
const INTERVAL: u64 = 20 * 3600;

/// A source in config.json. Built-in ones only need `id`, those people add have `url`.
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
    /// The last successful download, in seconds since 1970.
    at: u64,
    error: Option<String>,
    /// The topic of the pictures that are here now.
    topic: String,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Status {
    sources: BTreeMap<String, Fetch>,
}

/// What the settings say about keeping pictures.
struct Rules {
    /// How many each source keeps. Beyond that, the ones downloaded longest ago go.
    limit: usize,
    delete_used: bool,
    /// Pictures that were deleted after their turn, see `key`.
    used: HashSet<String>,
    /// Pictures that are never picked.
    skipped: HashSet<PathBuf>,
}

impl Rules {
    fn load(config: &config::Config) -> Result<Self> {
        let settings = &config.settings;
        let mut used = HashSet::new();
        if settings.delete_used {
            used.extend(config::load_state()?.used);
        }
        Ok(Self {
            limit: settings.keep_per_source,
            delete_used: settings.delete_used,
            used,
            skipped: config.skipped.iter().map(PathBuf::from).collect(),
        })
    }

    /// How many to download while `waiting` pictures are here and had no turn yet.
    /// Used ones make room by themselves, so then only the gap is filled and nothing is thrown away unseen.
    fn batch(&self, waiting: usize) -> usize {
        if self.delete_used {
            BATCH.min(self.limit.saturating_sub(waiting))
        } else {
            BATCH.min(self.limit)
        }
    }
}

/// How far the download of a source is, sent to the window.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Progress {
    id: String,
    done: usize,
    total: usize,
    percent: u8,
}

/// Where progress goes. In the background nobody watches: use `&|_| ()`.
pub type Report<'a> = &'a (dyn Fn(Progress) + Sync);

/// Counts finished pictures plus the part of the current one that has arrived. Reports only when the number grows.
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

    /// `part`: how much of the current picture has arrived, from 0 to 1.
    fn show(&mut self, part: f64) {
        let percent = ((self.done as f64 + part) * 100.0 / self.total as f64).min(100.0) as u8;
        // When a broken picture is given up halfway the number stands still, it never falls back.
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

/// A picture to download: its file name and address.
#[derive(Debug, PartialEq, Clone)]
struct Item {
    name: String,
    url: String,
}

/// Data from outside must not choose where files are written.
fn plain(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 120
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The folder that holds the folders of all sources.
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

/// The folders of the sources that are on.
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

/// The original error prints a long address. People only need to know which site, and why.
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

/// Receives the data and reports how much has arrived, from 0 to 1. No report when the site does not tell the length.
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

/// Large enough and landscape, or it would look blurry or lose most of itself when it fills the screen.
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
    // A temporary file starts with a dot, so it does not count as a picture while it is still arriving.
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

/// The pictures in the folder of a source, with the time each was downloaded.
fn pictures(dir: &Path) -> Result<Vec<(SystemTime, PathBuf)>> {
    Ok(fs::read_dir(dir)?
        .flatten()
        .filter(|e| supported(&e.path()))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect())
}

/// A change of pictures and a download can run at the same time, so the file may already be gone.
fn delete(path: &Path) -> std::io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// How a picture is remembered after it is deleted.
fn key(id: &str, name: &str) -> String {
    format!("{id}/{name}")
}

/// Deletes a downloaded picture that had its turn and returns the key to remember it by.
/// None when it was not downloaded by this app, or when it cannot be deleted right now.
pub fn discard(path: &Path) -> Option<String> {
    discard_in(&base().ok()?, path)
}

fn discard_in(base: &Path, path: &Path) -> Option<String> {
    let parts: Vec<Component> = path.strip_prefix(base).ok()?.components().collect();
    let [Component::Normal(id), Component::Normal(name)] = parts[..] else {
        return None;
    };
    let found = key(id.to_str()?, name.to_str()?);
    delete(path).ok()?;
    Some(found)
}

/// Removes the oldest pictures until `keep` are left. Never touches the ones in `protect`.
fn prune(dir: &Path, keep: usize, protect: &HashSet<PathBuf>) -> Result<()> {
    let mut files = pictures(dir)?;
    files.sort();
    let extra = files.len().saturating_sub(keep);
    for (_, path) in files
        .iter()
        .filter(|(_, p)| !protect.contains(p))
        .take(extra)
    {
        delete(path)?;
    }
    Ok(())
}

/// Pictures in use as wallpaper or lock screen. Deleting one would leave the screen empty.
fn in_use() -> Result<HashSet<PathBuf>> {
    let state = config::load_state()?;
    let used = [state.wallpaper, state.lock];
    Ok(used.into_iter().flatten().map(PathBuf::from).collect())
}

fn fetch(entry: &Entry, topic_changed: bool, rules: &Rules, report: Report) -> Result<()> {
    let dir = folder(&entry.id)?;
    fs::create_dir_all(&dir)?;
    let here = pictures(&dir)?;
    let in_use_now = in_use()?;
    let resting = here
        .iter()
        .filter(|(_, p)| in_use_now.contains(p) || rules.skipped.contains(p))
        .count();
    // Pictures of the old topic are about to go, so they do not count as waiting.
    let waiting = if topic_changed {
        0
    } else {
        here.len() - resting
    };
    let batch = rules.batch(waiting);
    let mut fresh = HashSet::new();
    if batch > 0 {
        fresh = download(entry, &dir, batch, rules, report)?;
    }
    let keep = if topic_changed {
        fresh.len()
    } else if rules.delete_used {
        // The limit is for pictures that still wait for their turn.
        rules.limit + resting
    } else {
        rules.limit
    };
    fresh.extend(in_use()?);
    prune(&dir, keep, &fresh)
}

/// Downloads up to `batch` pictures that are not here and were not used before. Returns their paths.
fn download(
    entry: &Entry,
    dir: &Path,
    batch: usize,
    rules: &Rules,
    report: Report,
) -> Result<HashSet<PathBuf>> {
    let is_known =
        |name: &str| dir.join(name).exists() || rules.used.contains(&key(&entry.id, name));
    let agent = agent();
    let mut fresh = HashSet::new();
    let mut failed = None;
    match sources::find(&agent, entry)? {
        // An address that opens a picture directly, usually another one each time: ask until a known one comes back.
        Found::Picture(mut data) => {
            let mut meter = Meter::new(&entry.id, batch, report);
            for left in (0..batch).rev() {
                let name = format!("{}.jpg", hash(&data));
                if is_known(&name) {
                    break;
                }
                let path = dir.join(name);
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
                .filter(|i| !is_known(&i.name))
                .take(ATTEMPTS)
                .collect();
            let mut meter = Meter::new(&entry.id, new.len().min(batch), report);
            for item in new {
                if fresh.len() == batch {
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
    // A few missing pictures are fine. Report an error only when not one arrived.
    if let (true, Some(e)) = (fresh.is_empty(), failed) {
        return Err(e);
    }
    Ok(fresh)
}

/// The window, the login and the timer are separate processes. Whoever comes later waits.
/// The lock is released when the returned value is dropped, even if the process is killed.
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

/// Downloads new pictures. `force`: even right after a download; `only`: just one source.
pub fn refresh(force: bool, only: Option<&str>, report: Report) -> Result<Status> {
    let _lock = one_at_a_time()?;
    let config = config::load()?;
    let rules = Rules::load(&config)?;
    let mut status = status()?;
    let now = seconds(SystemTime::now());
    let due: Vec<(&Entry, bool)> = config
        .sources
        .iter()
        .filter(|e| e.on && only.is_none_or(|id| id == e.id))
        .filter_map(|e| {
            let last = status.sources.get(&e.id).cloned().unwrap_or_default();
            let changed = last.at > 0 && last.topic != e.topic.trim();
            let due = force || changed || last.error.is_some() || now >= last.at + INTERVAL;
            due.then_some((e, changed))
        })
        .collect();
    // One thread for each source, so that a slow site does not hold up the others.
    let results: Vec<_> = std::thread::scope(|s| {
        let jobs: Vec<_> = due
            .iter()
            .map(|(entry, changed)| s.spawn(|| fetch(entry, *changed, &rules, report)))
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

/// Deletes the downloaded pictures of a source somebody added.
pub fn remove(id: &str) -> Result<Status> {
    let _lock = one_at_a_time()?;
    let dir = folder(id)?;
    if dir.exists() {
        prune(&dir, 0, &in_use()?)?;
        // A picture still in use keeps the folder from being empty. Leave it there.
        let _ = fs::remove_dir(&dir);
    }
    let mut status = status()?;
    status.sources.remove(id);
    config::save_online(&status)?;
    Ok(status)
}

/// Downloads without a window: at login (`login`) and every few hours from the timer.
/// Right after the computer starts the network is often not ready, so after an error it waits and tries again a few times.
pub fn automatic(login: bool) -> Result<()> {
    let mut force = match config::load()?.settings.refresh {
        Refresh::Daily => false,
        Refresh::Login if login => true,
        _ => return Ok(()),
    };
    for wait in [5, 20, 60, 180] {
        let status = refresh(force, None, &|_| ())?;
        // Later rounds only fetch the sources that failed.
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
    fn downloads_only_what_the_limit_leaves_room_for() {
        let rules = |limit, delete_used| Rules {
            limit,
            delete_used,
            used: HashSet::new(),
            skipped: HashSet::new(),
        };
        // Old pictures go to make room, so a full folder still gets new ones.
        assert_eq!(rules(30, false).batch(30), BATCH);
        assert_eq!(rules(5, false).batch(0), 5);
        // Pictures go only after their turn, so only the gap is filled.
        assert_eq!(rules(30, true).batch(0), BATCH);
        assert_eq!(rules(30, true).batch(28), 2);
        assert_eq!(rules(30, true).batch(30), 0);
        assert_eq!(rules(10, true).batch(30), 0);
    }

    #[test]
    fn discards_only_downloaded_pictures() {
        let base = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::create_dir(base.path().join("nasa")).unwrap();
        let picture = base.path().join("nasa").join("Ring 1.jpg");
        let own = outside.path().join("own.jpg");
        fs::write(&picture, "x").unwrap();
        fs::write(&own, "x").unwrap();
        let discard = |p: &Path| discard_in(base.path(), p);
        assert_eq!(discard(&picture), Some("nasa/Ring 1.jpg".into()));
        assert!(!picture.exists());
        // Already gone counts as deleted.
        assert_eq!(discard(&picture), Some("nasa/Ring 1.jpg".into()));
        assert_eq!(discard(&own), None);
        assert_eq!(discard(&base.path().join("nasa")), None);
        assert!(own.exists() && base.path().join("nasa").exists());
    }

    #[test]
    fn progress_only_goes_up_and_ends_at_100() {
        let seen = std::sync::Mutex::new(vec![]);
        let report = |p: Progress| seen.lock().unwrap().push((p.done, p.percent));
        let mut meter = Meter::new("x", 2, &report);
        meter.show(0.5);
        meter.show(0.1); // a broken picture, the next one starts from zero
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
