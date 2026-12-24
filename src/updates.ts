import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "./api";
import { formatSize, h, icon } from "./dom";
import { live, tr } from "./i18n";
import { changed, flush, store } from "./store";
import { toast } from "./ui";

const DAY = 24 * 3600 * 1000;
/** Thanh báo bản mới, nằm trên đầu trang. Không bao giờ tự cài khi chưa bấm. */
export const updateBar = h("div", { class: "update-bar", hidden: true });

export async function checkUpdates(manual: boolean) {
  if (!manual && (!store.settings.autoUpdate || Date.now() - store.settings.lastUpdateCheck < DAY)) return;
  try {
    const found = await api.updateCheck();
    store.settings.lastUpdateCheck = Date.now();
    changed();
    if (found) show(found);
    else if (manual) toast(tr(`Random Wallpaper ${store.env.version} is the latest version.`, `Random Wallpaper ${store.env.version} là bản mới nhất.`));
  } catch (e) {
    // Kiểm tra ngầm mà lỗi mạng thì thôi, lần mở sau thử lại.
    if (manual) toast(String(e), "error");
  }
}

function show(u: { version: string; page: string; size: number }) {
  const text = h("b", {}, live(`Random Wallpaper ${u.version} is available`, `Đã có Random Wallpaper ${u.version}`));
  const go = h("button", {}, live(`Update (${formatSize(u.size)})`, `Cập nhật (${formatSize(u.size)})`));
  go.onclick = async () => {
    go.disabled = true;
    go.textContent = tr("Downloading and installing…", "Đang tải và cài…");
    try {
      await flush();
      // Trên Windows ứng dụng thoát ngay tại đây, bộ cài sẽ tự mở lại bản mới.
      await api.updateApply();
      const restart = h("button", { onclick: async () => (await flush(), api.relaunch()) }, live("Restart Random Wallpaper", "Mở lại Random Wallpaper"));
      updateBar.replaceChildren(h("b", {}, live(`Random Wallpaper ${u.version} is installed.`, `Đã cài Random Wallpaper ${u.version}.`)), h("span", { class: "grow" }), restart, later);
    } catch (e) {
      toast(String(e), "error");
      show(u);
    }
  };
  const later = h("button", { class: "flat", title: live("Later", "Để sau"), onclick: () => (updateBar.hidden = true) }, icon("close", 14));
  const notes = h("button", { onclick: () => void openUrl(u.page) }, live("What's new", "Có gì mới"));
  updateBar.replaceChildren(text, h("span", { class: "grow" }), notes, go, later);
  updateBar.hidden = false;
}
