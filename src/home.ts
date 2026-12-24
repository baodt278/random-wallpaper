import { download, reveal, setAutostart, setLockSupport, setSource, shuffle } from "./actions";
import { thumb, type Target } from "./api";
import { formatTime, h, icon } from "./dom";
import { tr } from "./i18n";
import { changed, onlineSources, store } from "./store";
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

/** Bật nguồn ảnh trên mạng. Ảnh tải sẵn về máy nên lúc đổi ảnh không cần mạng. */
function onlineOptions() {
  const s = store.settings;
  const row = (id: "bing" | "wallhaven", text: string, ...extra: Node[]) => {
    const c = check(text, s[id]);
    c.input.disabled = store.downloading;
    c.input.addEventListener("change", () => void setSource(id, c.input.checked));
    const { at, error } = store.online[id];
    const note = !s[id] || store.downloading ? "" : error ? error : at ? tr(`Last download ${formatTime(at)}`, `Tải gần nhất ${formatTime(at)}`) : "";
    return h("div", { class: "source" }, c.el, ...(s[id] ? extra : []), note && h("small", { class: error ? "error-text" : "muted" }, note));
  };
  const topic = h("input", { value: s.wallhavenTopic, disabled: store.downloading, placeholder: tr("Topic: mountain, space, city…", "Chủ đề tiếng Anh: mountain, space…"), "aria-label": tr("Topic", "Chủ đề"), spellcheck: false, maxLength: 80 });
  topic.addEventListener("change", () => ((s.wallhavenTopic = topic.value.trim()), void download()));
  const from = (value: typeof s.pickFrom, text: string, title: string) =>
    h("button", { class: s.pickFrom === value ? "on" : "", title, onclick: () => ((s.pickFrom = value), changed()) }, text);
  const any = onlineSources.some(([id]) => s[id]);
  return h(
    "div",
    { class: "options" },
    h("b", { class: "with-icon" }, icon("globe", 17), tr("Free pictures from the web", "Ảnh miễn phí trên mạng")),
    row("bing", tr("Bing: a new landscape every day", "Bing: mỗi ngày một ảnh phong cảnh mới")),
    row("wallhaven", tr("Wallhaven: random wallpapers", "Wallhaven: hình nền ngẫu nhiên"), topic),
    any &&
      h(
        "div",
        { class: "source" },
        tr("Pick from", "Bốc ảnh từ"),
        h(
          "div",
          { class: "segments" },
          from("mix", tr("Mix", "Trộn cả hai"), tr("Your pictures and web pictures get equal chances", "Ảnh trên máy và ảnh từ mạng có cơ hội ngang nhau")),
          from("local", tr("My folders", "Ảnh trên máy"), tr("Only pictures from your folders", "Chỉ ảnh trong các thư mục của bạn")),
          from("web", tr("Web", "Ảnh từ mạng"), tr("Only downloaded pictures", "Chỉ ảnh tải từ mạng")),
        ),
      ),
    any &&
      h("div", {}, h("button", { disabled: store.downloading, onclick: () => void download() }, store.downloading ? tr("Downloading…", "Đang tải…") : tr("Download new pictures", "Tải ảnh mới"))),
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
      onlineOptions(),
    );
  }
  return { el, paint };
}
