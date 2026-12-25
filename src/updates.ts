import { openUrl } from "@tauri-apps/plugin-opener";
import { api, type Update } from "./api";
import { formatSize, isUpdateCheckDue } from "./core";
import { h, icon } from "./dom";
import { live, tr } from "./i18n";
import { changed, flush, store } from "./store";
import { toast } from "./ui";

/** Tells about a new version. Nothing is ever installed without a click. */
export const updateBar = h("div", { class: "update-bar", hidden: true });

export async function checkUpdates(manual: boolean) {
  const { settings, env } = store;
  if (!manual && !(env.updates && settings.autoUpdate && isUpdateCheckDue(settings.lastUpdateCheck, Date.now()))) return;
  try {
    const found = await api.updateCheck();
    settings.lastUpdateCheck = Date.now();
    changed();
    if (found) show(found);
    else if (manual) toast(tr(`${env.name} ${env.version} is the latest version.`, `${env.name} ${env.version} là bản mới nhất.`));
  } catch (e) {
    // No network during a silent check is fine, the next start tries again.
    if (manual) toast(String(e), "error");
  }
}

function show(u: Update) {
  const { name } = store.env;
  const text = h("b", {}, live(`${name} ${u.version} is available`, `Đã có ${name} ${u.version}`));
  const later = h("button", { class: "flat", title: live("Later", "Để sau"), onclick: () => (updateBar.hidden = true) }, icon("close", 14));
  const notes = h("button", { onclick: () => void openUrl(u.page) }, live("What's new", "Có gì mới"));
  const go = h("button", {}, live(`Update (${formatSize(u.size)})`, `Cập nhật (${formatSize(u.size)})`));
  go.onclick = async () => {
    go.disabled = true;
    go.textContent = tr("Downloading and installing…", "Đang tải và cài…");
    try {
      await flush();
      // On Windows the app quits right here and the installer reopens it.
      await api.updateApply();
      const restart = h("button", { onclick: async () => (await flush(), api.relaunch()) }, live(`Restart ${name}`, `Mở lại ${name}`));
      updateBar.replaceChildren(h("b", {}, live(`${name} ${u.version} is installed.`, `Đã cài ${name} ${u.version}.`)), h("span", { class: "grow" }), restart, later);
    } catch (e) {
      toast(String(e), "error");
      show(u);
    }
  };
  updateBar.replaceChildren(text, h("span", { class: "grow" }), notes, go, later);
  updateBar.hidden = false;
}
