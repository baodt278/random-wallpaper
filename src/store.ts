import { api, type Environment, type Folder, type OnlineStatus, type Progress, type Source, type State } from "./api";
import type { Look } from "./appearance";
import { setLang, tr, type Lang } from "./i18n";
import { builtins } from "./sources";
import { toast } from "./ui";

const defaults = {
  lang: "en" as Lang,
  look: "classic" as Look,
  theme: "auto" as "auto" | "light" | "dark",
  /** Percent. Below 100 the desktop shows through. */
  opacity: 100,
  sidebar: true,
  sidebarWidth: 250,
  changeWallpaper: true,
  changeLock: true,
  sameImage: false,
  /** Where to pick from when a source on the web is on. */
  pickFrom: "mix" as "mix" | "local" | "web",
  /** When to download new pictures from the sources that are on. */
  refresh: "daily" as "daily" | "login" | "manual",
  /** How many downloaded pictures each source keeps. */
  keepPerSource: 30,
  /** Delete a downloaded picture once another one takes its place, and never download it again. */
  deleteUsed: false,
  autoUpdate: true,
  lastUpdateCheck: 0,
};
export type Settings = typeof defaults;

export const store = {
  folders: [] as string[],
  /** Pictures that are never picked. */
  skipped: [] as string[],
  settings: { ...defaults },
  env: {} as Environment,
  state: { wallpaper: null, lock: null, changedAt: 0, error: null } as State,
  /** Sources on the web: off until the person turns them on. */
  sources: [] as Source[],
  online: { sources: {} } as OnlineStatus,
  downloading: false,
  /** Sources being downloaded. null: still asking the site which pictures it has. */
  progress: new Map<string, Progress | null>(),
  /** What the scan of the folders found, in the same order as `folders`. */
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
  // Changing pictures at login is what this app is for, so it is on from the very first start.
  if (first) {
    store.env.autostart = await api.setAutostart(true).catch(() => false);
    changed();
  }
}

function loadSources(c: Record<string, unknown>) {
  const saved = Array.isArray(c.sources) ? (c.sources as Source[]) : [];
  // Versions 0.2 and 0.3 kept the first two sources right in the settings.
  const old = store.settings as unknown as Record<string, unknown>;
  const blank = (id: string): Source => ({ id, on: old[id] === true, topic: id === "wallhaven" ? String(old.wallhavenTopic ?? "") : "", name: "", url: "" });
  const known = builtins.map((b) => saved.find((s) => s.id === b.id) ?? blank(b.id));
  store.sources = [...known, ...saved.filter((s) => s.url)];
  for (const key of ["bing", "wallhaven", "wallhavenTopic"]) delete old[key];
}

export const sourceFolder = (id: string) => store.env.onlineFolder + (store.env.windows ? "\\" : "/") + id;
/** The source a folder of downloaded pictures belongs to, undefined for any other folder. */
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
/** Redraws at once; writing to disk waits so that quick changes are saved together. */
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
