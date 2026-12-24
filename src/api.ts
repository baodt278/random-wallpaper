import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export interface Image {
  path: string;
  name: string;
  size: number;
  modified: number;
}

export interface Folder {
  path: string;
  exists: boolean;
  images: Image[];
}

export type Target = "wallpaper" | "lock" | "both";
/** missing: cần cài tiện ích GNOME; relogin: đã cài, chờ đăng nhập lại. */
export type LockSupport = "missing" | "relogin" | "ready";

/** Phần Rust ghi, giao diện chỉ đọc. */
export interface State {
  wallpaper: string | null;
  lock: string | null;
  changedAt: number;
  error: string | null;
}

export interface Fetch {
  at: number;
  error: string | null;
}
/** Kết quả tải ảnh của từng nguồn trên mạng. */
export type OnlineSource = "bing" | "wallhaven";
export type OnlineStatus = Record<OnlineSource, Fetch>;

export interface Update {
  version: string;
  page: string;
  size: number;
}

export interface Environment {
  version: string;
  windows: boolean;
  defaultFolders: string[];
  autostart: boolean;
  lockSupport: LockSupport;
  onlineFolders: Record<OnlineSource, string>;
}

export const api = {
  environment: () => invoke<Environment>("environment"),
  setLanguage: (lang: string) => invoke<void>("set_language", { lang }),
  loadConfig: () => invoke<Record<string, unknown>>("load_config"),
  saveConfig: (config: unknown) => invoke<void>("save_config", { config }),
  state: () => invoke<State>("state"),
  scan: (folders: string[]) => invoke<Folder[]>("scan", { folders }),
  shuffle: (target: Target) => invoke<State>("shuffle_now", { target }),
  useImage: (path: string, target: Target) => invoke<State>("use_image", { path, target }),
  setAutostart: (on: boolean) => invoke<boolean>("set_autostart", { on }),
  setLockSupport: (on: boolean) => invoke<LockSupport>("set_lock_support", { on }),
  onlineStatus: () => invoke<OnlineStatus>("online_status"),
  onlineRefresh: () => invoke<OnlineStatus>("online_refresh"),
  updateCheck: () => invoke<Update | null>("update_check"),
  updateApply: () => invoke<void>("update_apply"),
  relaunch: () => invoke<void>("relaunch"),
};

/** Địa chỉ ảnh thu nhỏ do phần Rust tạo. */
export const thumb = (path: string, width: 320 | 960) => `${convertFileSrc(path, "thumb")}?w=${width}`;
