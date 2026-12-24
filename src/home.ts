import { reveal, setAutostart, setLockSupport, shuffle } from "./actions";
import { thumb, type Target } from "./api";
import { h, icon } from "./dom";
import { tr } from "./i18n";
import { changed, store } from "./store";
import { check } from "./ui";

const fileName = (path: string) => path.split(/[\\/]/).pop()!;

function pane(target: Exclude<Target, "both">) {
  const lock = target === "lock";
  // Chưa có tiện ích thì GNOME lấy ảnh nền làm mờ, nên vẽ đúng như vậy.
  const borrowed = lock && store.env.lockSupport !== "ready";
  const path = borrowed ? store.state.wallpaper : store.state[target];
  const now = new Date();
  const locale = store.settings.lang;
  const picture = path && h("img", { class: borrowed ? "blurred" : "", src: thumb(path, 960), alt: "", onerror: (e: Event) => ((e.target as HTMLElement).hidden = true) });
  return h(
    "section",
    { class: "pane" },
    h("h2", {}, icon(target, 18), lock ? tr("Lock screen", "Ảnh khoá") : tr("Wallpaper", "Ảnh nền")),
    h(
      "div",
      { class: "screen" },
      picture,
      lock &&
        path &&
        h(
          "div",
          { class: "clock" },
          h("b", {}, now.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" })),
          now.toLocaleDateString(locale, { weekday: "long", day: "numeric", month: "long" }),
        ),
    ),
    h("p", { class: "name muted", title: path ?? "" }, path ? fileName(path) : tr("Not changed yet", "Chưa đổi lần nào")),
    h(
      "div",
      { class: "actions" },
      h("button", { class: "primary", disabled: borrowed, onclick: () => void shuffle(target) }, tr("Another picture", "Đổi ảnh khác")),
      h("button", { disabled: !path, onclick: () => void reveal(path!) }, tr("Show in folder", "Mở thư mục chứa")),
    ),
  );
}

function lockNotice() {
  const { lockSupport } = store.env;
  if (lockSupport === "ready") return null;
  if (lockSupport === "relogin")
    return h("div", { class: "notice" }, icon("lock", 20), h("span", {}, tr("Almost done: log out and back in once, then the lock screen shows its own picture.", "Sắp xong: đăng xuất rồi đăng nhập lại một lần là màn hình khoá có ảnh riêng.")));
  return h(
    "div",
    { class: "notice" },
    icon("lock", 20),
    h("span", {}, tr("GNOME shows the blurred wallpaper on the lock screen. A small GNOME extension that comes with this app gives it its own picture.", "GNOME lấy ảnh nền làm mờ để làm màn hình khoá. Muốn có ảnh khoá riêng thì cần cài tiện ích GNOME nhỏ đi kèm ứng dụng này.")),
    h("button", { class: "primary", onclick: () => void setLockSupport(true) }, tr("Install", "Cài tiện ích")),
  );
}

export function homePage() {
  const el = h("div", { class: "page home" });
  function paint() {
    const s = store.settings;
    const option = (text: string, on: boolean, run: (on: boolean) => void, disabled = false) => {
      const c = check(text, on);
      c.input.disabled = disabled;
      c.input.addEventListener("change", () => run(c.input.checked));
      return c.el;
    };
    const setting = (key: "changeWallpaper" | "changeLock" | "sameImage", text: string, disabled = false) => {
      const c = option(text, s[key], (on) => ((s[key] = on), changed()), disabled);
      c.classList.add("sub");
      return c;
    };
    const off = !store.env.autostart;
    const removable = !store.env.windows && store.env.lockSupport !== "missing";
    el.replaceChildren(
      ...(store.state.error
        ? [h("div", { class: "notice bad" }, h("span", { class: "pre" }, tr(`The last change failed: ${store.state.error}`, `Lần đổi gần nhất bị lỗi: ${store.state.error}`)))]
        : []),
      ...[lockNotice()].filter((n) => n !== null),
      h("div", { class: "pair" }, pane("wallpaper"), pane("lock")),
      h(
        "div",
        { class: "options" },
        option(tr("Change pictures every time I log in", "Tự đổi ảnh mỗi khi mở máy"), store.env.autostart, (on) => void setAutostart(on)),
        setting("changeWallpaper", tr("Wallpaper", "Đổi ảnh nền"), off),
        setting("changeLock", tr("Lock screen", "Đổi ảnh khoá"), off),
        option(tr("Use the same picture for both", "Dùng chung một ảnh cho cả hai"), s.sameImage, (on) => ((s.sameImage = on), changed())),
        removable && h("div", {}, h("button", { onclick: () => void setLockSupport(false) }, tr("Remove the lock screen extension", "Gỡ tiện ích màn hình khoá"))),
      ),
    );
  }
  return { el, paint };
}
