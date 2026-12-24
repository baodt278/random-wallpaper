#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod lang;
mod library;
mod online;
mod platform;
mod shuffle;
mod thumbs;
mod update;

use config::State;
use percent_encoding::percent_decode_str;
use platform::LockSupport;
use serde::Serialize;
use serde_json::Value;
use shuffle::Target;
use std::path::PathBuf;
use tauri::{
    http::{Request, Response},
    Emitter,
};
use tokio::sync::Semaphore;

type Reply<T> = Result<T, String>;

fn text(e: anyhow::Error) -> String {
    format!("{e:#}")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Environment {
    version: &'static str,
    windows: bool,
    default_folders: Vec<String>,
    autostart: bool,
    lock_support: LockSupport,
    /// Thư mục chứa ảnh tải về, mỗi nguồn một thư mục con mang tên id của nó.
    online_folder: PathBuf,
}

#[tauri::command(async)]
fn environment() -> Environment {
    Environment {
        version: env!("CARGO_PKG_VERSION"),
        windows: cfg!(windows),
        default_folders: platform::default_folders(),
        autostart: platform::autostart(),
        lock_support: platform::lock_support(),
        online_folder: online::base().unwrap_or_default(),
    }
}

#[tauri::command]
fn set_language(lang: String) {
    lang::set(&lang);
}

#[tauri::command(async)]
fn load_config() -> Reply<Value> {
    config::load_raw().map_err(text)
}

#[tauri::command(async)]
fn save_config(config: Value) -> Reply<()> {
    config::save_raw(&config).map_err(text)
}

#[tauri::command(async)]
fn state() -> Reply<State> {
    config::load_state().map_err(text)
}

#[tauri::command(async)]
fn scan(folders: Vec<String>) -> Vec<library::Folder> {
    library::scan(&folders)
}

#[tauri::command(async)]
fn shuffle_now(target: Target) -> Reply<State> {
    shuffle::random(target).map_err(text)
}

#[tauri::command(async)]
fn use_image(path: String, target: Target) -> Reply<State> {
    shuffle::exact(&path, target).map_err(text)
}

#[tauri::command(async)]
fn set_autostart(on: bool) -> Reply<bool> {
    platform::set_autostart(on).map_err(text)?;
    Ok(platform::autostart())
}

#[tauri::command(async)]
fn set_lock_support(on: bool) -> Reply<LockSupport> {
    platform::set_lock_support(on).map_err(text)
}

#[tauri::command(async)]
fn online_status() -> Reply<online::Status> {
    online::status().map_err(text)
}

#[tauri::command(async)]
fn online_refresh(app: tauri::AppHandle, only: Option<String>) -> Reply<online::Status> {
    let report = |p: online::Progress| {
        let _ = app.emit("download-progress", p);
    };
    online::refresh(true, only.as_deref(), &report).map_err(text)
}

/// Bật hoặc tắt bộ hẹn giờ của hệ điều hành.
#[tauri::command(async)]
fn set_daily(on: bool) -> Reply<()> {
    platform::set_daily(on).map_err(text)
}

#[tauri::command(async)]
fn online_remove(id: String) -> Reply<online::Status> {
    online::remove(&id).map_err(text)
}

#[tauri::command(async)]
fn update_check() -> Reply<Option<update::UpdateInfo>> {
    update::check().map_err(text)
}

#[tauri::command(async)]
fn update_apply(app: tauri::AppHandle) -> Reply<()> {
    update::apply().map_err(text)?;
    if cfg!(windows) {
        app.exit(0);
    }
    Ok(())
}

#[tauri::command]
fn relaunch(app: tauri::AppHandle) {
    app.request_restart();
}

/// Ảnh 4K giải mã ra hàng chục MB, nên chỉ thu nhỏ vài ảnh cùng lúc.
static DECODERS: Semaphore = Semaphore::const_new(4);

/// `thumb://localhost/<đường dẫn đã mã hoá>?w=320`
async fn thumb(request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let uri = request.uri();
    let path = percent_decode_str(uri.path().trim_start_matches('/'))
        .decode_utf8_lossy()
        .into_owned();
    let width = uri
        .query()
        .and_then(|q| q.split('&').find_map(|p| p.strip_prefix("w=")))
        .and_then(|w| w.parse().ok())
        .unwrap_or(320);
    let _permit = DECODERS.acquire().await;
    let made = tauri::async_runtime::spawn_blocking(move || {
        thumbs::jpeg(&PathBuf::from(path), width)
    })
    .await;
    match made {
        Ok(Ok(data)) => Response::builder()
            .header("Content-Type", "image/jpeg")
            .body(data),
        _ => Response::builder().status(404).body(vec![]),
    }
    .unwrap()
}

fn main() {
    let asked = |flag: &str| std::env::args().any(|a| a == flag);
    let (shuffle, download) = (asked("--shuffle"), asked("--download"));
    if shuffle || download {
        if let Ok(c) = config::load() {
            lang::set(&c.settings.lang);
        }
        // Đổi ảnh ngay từ ảnh có sẵn, rồi mới tải thêm cho những lần sau.
        let changed = if shuffle { shuffle::at_login() } else { Ok(()) };
        let results = [changed, online::automatic(shuffle)];
        let errors: Vec<_> = results.into_iter().filter_map(|r| r.err()).collect();
        for e in &errors {
            eprintln!("{e:#}");
        }
        std::process::exit(i32::from(!errors.is_empty()));
    }
    // File .exe chạy thẳng có thể bị chuyển chỗ, nên mỗi lần mở lại ghi đúng đường dẫn.
    if !cfg!(debug_assertions) && platform::autostart() {
        let _ = platform::set_autostart(true);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .register_asynchronous_uri_scheme_protocol("thumb", |_, request, responder| {
            tauri::async_runtime::spawn(async move { responder.respond(thumb(request).await) });
        })
        .invoke_handler(tauri::generate_handler![
            environment,
            set_language,
            load_config,
            save_config,
            state,
            scan,
            shuffle_now,
            use_image,
            set_autostart,
            set_lock_support,
            online_status,
            online_refresh,
            online_remove,
            set_daily,
            update_check,
            update_apply,
            relaunch
        ])
        .run(tauri::generate_context!())
        .expect("error while running Random Wallpaper");
}
