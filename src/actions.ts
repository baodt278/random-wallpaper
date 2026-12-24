import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { api, type OnlineSource, type State, type Target } from "./api";
import { tr } from "./i18n";
import { changed, flush, rescan, store } from "./store";
import { attempt, confirmBox, toast } from "./ui";

let busy = false;
/** Chỉ đổi một lần một lúc; bấm dồn dập thì các lần sau bị bỏ qua. */
async function change(run: () => Promise<State>) {
  if (busy) return;
  busy = true;
  document.body.classList.add("busy");
  // Phần Rust đọc cài đặt từ đĩa, nên phải ghi xong trước.
  await flush();
  if (!(await attempt(async () => (store.state = await run())))) store.state = await api.state().catch(() => store.state);
  busy = false;
  document.body.classList.remove("busy");
  changed();
}

/** Ubuntu chưa có tiện ích thì đổi ảnh khoá cũng chưa thấy gì, phải nói rõ kẻo tưởng bị lỗi. */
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

/** Tải ảnh mới từ các nguồn đang bật. */
export async function download() {
  if (store.downloading) return;
  store.downloading = true;
  changed();
  await flush();
  await attempt(async () => (store.online = await api.onlineRefresh()));
  store.downloading = false;
  await attempt(rescan);
}

export async function setSource(source: OnlineSource, on: boolean) {
  store.settings[source] = on;
  await attempt(rescan);
  if (on) await download();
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
