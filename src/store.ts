import { api, type Environment, type Folder, type OnlineStatus, type Progress, type Source, type State } from "./api";
import type { Look } from "./appearance";
import { setLang, tr, type Lang } from "./i18n";
import { builtins } from "./sources";
import { toast } from "./ui";

const defaults = {
  lang: "en" as Lang,
  look: "classic" as Look,
  theme: "auto" as "auto" | "light" | "dark",
  /** Phần trăm; dưới 100 thì nhìn xuyên thấy màn hình phía sau. */
  opacity: 100,
  sidebar: true,
  sidebarWidth: 250,
  changeWallpaper: true,
  changeLock: true,
  sameImage: false,
  /** Bốc ảnh từ đâu khi có nguồn trên mạng đang bật. */
  pickFrom: "mix" as "mix" | "local" | "web",
  /** Khi nào tự tải ảnh mới từ các nguồn đang bật. */
  refresh: "daily" as "daily" | "login" | "manual",
  autoUpdate: true,
  lastUpdateCheck: 0,
};
export type Settings = typeof defaults;

export const store = {
  folders: [] as string[],
  /** Ảnh không bao giờ được chọn. */
  skipped: [] as string[],
  settings: { ...defaults },
  env: {} as Environment,
  state: { wallpaper: null, lock: null, changedAt: 0, error: null } as State,
  /** Nguồn trên mạng: tắt cho tới khi người dùng bật. */
  sources: [] as Source[],
  online: { sources: {} } as OnlineStatus,
  downloading: false,
  /** Các nguồn đang tải; null là đang hỏi trang xem có ảnh gì. */
  progress: new Map<string, Progress | null>(),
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
  loadSources(c);
  applyLang();
  store.state = await api.state();
  store.online = await api.onlineStatus();
  // Đổi ảnh khi mở máy là việc chính của ứng dụng, nên bật sẵn từ lần mở đầu tiên.
  if (first) {
    store.env.autostart = await api.setAutostart(true).catch(() => false);
    changed();
  }
}

function loadSources(c: Record<string, unknown>) {
  const saved = Array.isArray(c.sources) ? (c.sources as Source[]) : [];
  // Bản 0.2 và 0.3 ghi hai nguồn đầu tiên ngay trong phần cài đặt.
  const old = store.settings as unknown as Record<string, unknown>;
  const blank = (id: string): Source => ({ id, on: old[id] === true, topic: id === "wallhaven" ? String(old.wallhavenTopic ?? "") : "", name: "", url: "" });
  const known = builtins.map((b) => saved.find((s) => s.id === b.id) ?? blank(b.id));
  store.sources = [...known, ...saved.filter((s) => s.url)];
  for (const key of ["bing", "wallhaven", "wallhavenTopic"]) delete old[key];
}

export const sourceFolder = (id: string) => store.env.onlineFolder + (store.env.windows ? "\\" : "/") + id;
/** Nguồn ứng với thư mục ảnh tải về, không phải thì undefined. */
export const sourceOf = (path: string) => store.sources.find((s) => sourceFolder(s.id) === path);

export async function rescan() {
  const online = store.sources.filter((s) => s.on).map((s) => sourceFolder(s.id));
  store.library = await api.scan([...store.folders, ...online]);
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
  const { folders, skipped, sources, settings } = store;
  try {
    await api.saveConfig({ folders, skipped, sources, settings });
  } catch (e) {
    toast(tr(`Could not save settings: ${e}`, `Không lưu được cấu hình: ${e}`), "error");
  }
}
