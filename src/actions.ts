import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { api, type Source, type State, type Target } from "./api";
import { tr } from "./i18n";
import { changed, flush, rescan, store } from "./store";
import { attempt, confirmBox, toast } from "./ui";

let busy = false;
/** One change at a time. Clicks that come in the meantime are ignored. */
async function change(run: () => Promise<State>) {
  if (busy) return;
  busy = true;
  document.body.classList.add("busy");
  // The Rust side reads the settings from disk, so they must be written first.
  await flush();
  if (!(await attempt(async () => (store.state = await run())))) store.state = await api.state().catch(() => store.state);
  busy = false;
  document.body.classList.remove("busy");
  // The change may have deleted pictures that the Library still shows.
  if (store.settings.deleteUsed) await attempt(rescan);
  else changed();
}

/** On Ubuntu without the extension a new lock screen picture does not show yet. Say so, or it looks broken. */
function lockHint(target: Target) {
  if (target !== "lock" || store.env.lockSupport === "ready") return;
  toast(
    store.env.lockSupport === "missing"
      ? tr("Saved, but GNOME will not show it until you install the lock screen extension (In use tab).", "Đã lưu, nhưng GNOME chỉ hiện ảnh này sau khi bạn cài tiện ích màn hình khoá (ở tab Đang dùng).")
      : tr("Saved. It shows after you log out and back in once.", "Đã lưu. Ảnh sẽ hiện sau khi bạn đăng xuất rồi đăng nhập lại một lần."),
  );
}

export const shuffle = (target: Target) => change(() => api.shuffle(target)).then(() => lockHint(target));
export const useImage = (path: string, target: Target) => change(() => api.useImage(path, target)).then(() => lockHint(target));
export const reveal = (path: string) => attempt(() => revealItemInDir(path));

export async function addFolder() {
  const picked = await open({ directory: true, multiple: true, title: tr("Add picture folders", "Thêm thư mục ảnh") });
  const added = (picked ?? []).filter((p) => !store.folders.includes(p));
  if (!added.length) return;
  store.folders = [...store.folders, ...added];
  await rescan();
  const n = store.library.filter((f) => added.includes(f.path)).reduce((sum, f) => sum + f.images.length, 0);
  toast(tr(`Added ${n} picture(s).`, `Đã thêm ${n} ảnh.`));
}

export async function removeFolder(path: string) {
  const text = tr(`Stop using pictures from this folder? The files stay where they are.\n\n${path}`, `Không dùng ảnh trong thư mục này nữa? File ảnh vẫn giữ nguyên.\n\n${path}`);
  if (!(await confirmBox(tr("Remove folder?", "Bỏ thư mục?"), text, tr("Remove", "Bỏ")))) return;
  store.folders = store.folders.filter((f) => f !== path);
  await rescan();
}

/** Downloads new pictures from one source, or from every source that is on. */
export async function download(only?: string) {
  if (store.downloading) return;
  store.downloading = true;
  store.progress = new Map(store.sources.filter((s) => s.on && (!only || s.id === only)).map((s) => [s.id, null]));
  changed();
  await flush();
  await attempt(async () => (store.online = await api.onlineRefresh(only)));
  store.downloading = false;
  store.progress.clear();
  await attempt(rescan);
}

/** The timer of the operating system is only needed for "every day" with at least one source on. */
export const syncDaily = () => attempt(() => api.setDaily(store.settings.refresh === "daily" && store.sources.some((s) => s.on)));

/** A download in the background may have added pictures while the window was open. */
export async function catchUp() {
  if (store.downloading) return;
  const online = await api.onlineStatus();
  if (JSON.stringify(online) === JSON.stringify(store.online)) return;
  store.online = online;
  await rescan();
}

export async function setSource(source: Source, on: boolean) {
  source.on = on;
  void syncDaily();
  await attempt(rescan);
  if (on) await download(source.id);
}

export async function addSource(name: string, url: string) {
  const id = `custom-${crypto.randomUUID().slice(0, 8)}`;
  store.sources.push({ id, name, url, topic: "", on: true });
  void syncDaily();
  await download(id);
}

export async function removeSource(source: Source) {
  const text = tr(`Remove "${source.name}" and the pictures downloaded from it?`, `Xoá "${source.name}" và các ảnh đã tải từ nguồn này?`);
  if (!(await confirmBox(tr("Remove source?", "Xoá nguồn?"), text, tr("Remove", "Xoá"), true))) return;
  store.sources = store.sources.filter((s) => s !== source);
  void syncDaily();
  await attempt(async () => (store.online = await api.onlineRemove(source.id)));
  await rescan();
}

export function toggleSkip(path: string) {
  store.skipped = store.skipped.includes(path) ? store.skipped.filter((p) => p !== path) : [...store.skipped, path];
  changed();
}

export const setAutostart = (on: boolean) =>
  attempt(async () => (store.env.autostart = await api.setAutostart(on))).then(changed);

export async function setLockSupport(on: boolean) {
  await attempt(async () => (store.env.lockSupport = await api.setLockSupport(on)));
  changed();
}
