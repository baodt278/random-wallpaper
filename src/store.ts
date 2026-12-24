import { api, type Environment, type Folder, type State } from "./api";
import type { Look } from "./appearance";
import { setLang, tr, type Lang } from "./i18n";
import { toast } from "./ui";

const defaults = {
  lang: (navigator.language.startsWith("vi") ? "vi" : "en") as Lang,
  look: "classic" as Look,
  theme: "auto" as "auto" | "light" | "dark",
  /** Phần trăm; dưới 100 thì nhìn xuyên thấy màn hình phía sau. */
  opacity: 100,
  sidebar: true,
  sidebarWidth: 250,
  changeWallpaper: true,
  changeLock: true,
  sameImage: false,
};
export type Settings = typeof defaults;

export const store = {
  folders: [] as string[],
  /** Ảnh không bao giờ được chọn. */
  skipped: [] as string[],
  settings: { ...defaults },
  env: {} as Environment,
  state: { wallpaper: null, lock: null, changedAt: 0, error: null } as State,
  /** Kết quả quét các thư mục, theo đúng thứ tự `folders`. */
  library: [] as Folder[],
};

const listeners = new Set<() => void>();
export const onChange = (f: () => void) => listeners.add(f);

export async function loadStore() {
  store.env = await api.environment();
  const c = await api.loadConfig();
  const first = !Array.isArray(c.folders);
  store.folders = first ? store.env.defaultFolders : (c.folders as string[]);
  if (Array.isArray(c.skipped)) store.skipped = c.skipped as string[];
  Object.assign(store.settings, c.settings);
  applyLang();
  store.state = await api.state();
  // Đổi ảnh khi mở máy là việc chính của ứng dụng, nên bật sẵn từ lần mở đầu tiên.
  if (first) {
    store.env.autostart = await api.setAutostart(true).catch(() => false);
    changed();
  }
}

export async function rescan() {
  store.library = await api.scan(store.folders);
  changed();
}

function applyLang() {
  if (setLang(store.settings.lang)) void api.setLanguage(store.settings.lang);
}

let timer = 0;
let pending = false;
/** Báo giao diện vẽ lại ngay, còn ghi đĩa thì gộp các thay đổi liên tiếp. */
export function changed() {
  applyLang();
  listeners.forEach((f) => f());
  pending = true;
  clearTimeout(timer);
  timer = window.setTimeout(flush, 300);
}

export async function flush() {
  if (!pending) return;
  pending = false;
  const { folders, skipped, settings } = store;
  try {
    await api.saveConfig({ folders, skipped, settings });
  } catch (e) {
    toast(tr(`Could not save settings: ${e}`, `Không lưu được cấu hình: ${e}`), "error");
  }
}
