import { getCurrentWindow } from "@tauri-apps/api/window";
import { addFolder, catchUp, removeFolder, reveal, setSource, shuffle, syncDaily } from "./actions";
import { api, thumb } from "./api";
import { appearanceFields, applyAppearance } from "./appearance";
import { formatTime, h, icon, type IconName } from "./dom";
import { homePage } from "./home";
import { live, tr, type Text } from "./i18n";
import { allImages, libraryPage, type View } from "./library";
import { sourceName, sourcesPage } from "./sources";
import { changed, flush, loadStore, onChange, rescan, sourceOf, store } from "./store";
import { checkUpdates, updateBar } from "./updates";
import "./style.css";
import "./looks.css";
import { attempt, check, field, menu, modal, type MenuItem } from "./ui";

let page: "home" | "library" | "sources" = "home";
let view: View = "all";

async function start() {
  await loadStore();
  document.documentElement.dataset.os = store.env.windows ? "windows" : "linux";
  applyAppearance();

  // ---- Thanh công cụ ----
  const big = (name: IconName, text: Text, title: Text, run: () => void) => h("button", { class: "big", title, onclick: run }, icon(name, 26), h("span", {}, text));
  const drag = (tag: "span" | "div", cls: string) => h(tag, { class: cls, "data-drag": "" });
  const toolbar = h(
    "nav",
    { class: "toolbar", "data-drag": "" },
    big("shuffle", live("Shuffle", "Đổi ngay"), live("New wallpaper and lock screen (Ctrl+R)", "Đổi cả ảnh nền và ảnh khoá (Ctrl+R)"), () => void shuffle("both")),
    big("wallpaper", live("Wallpaper", "Ảnh nền"), live("Change only the wallpaper", "Chỉ đổi ảnh nền"), () => void shuffle("wallpaper")),
    big("lock", live("Lock screen", "Ảnh khoá"), live("Change only the lock screen", "Chỉ đổi ảnh khoá"), () => void shuffle("lock")),
    h("i", { class: "sep" }),
    big("addFolder", live("Add folder", "Thêm thư mục"), live("Add a folder with pictures (Ctrl+O)", "Thêm thư mục ảnh (Ctrl+O)"), () => void attempt(addFolder)),
    big("sidebar", live("Sidebar", "Thanh bên"), live("Show/hide the sidebar (Ctrl+B)", "Ẩn/hiện thanh bên (Ctrl+B)"), toggleSidebar),
    h("i", { class: "sep" }),
    big("settings", live("Settings", "Cài đặt"), live("Language, look and updates", "Ngôn ngữ, giao diện và cập nhật"), () => void openSettings()),
    big("help", live("Help", "Trợ giúp"), live("Shortcuts and tips", "Phím tắt và mẹo"), () => void openHelp()),
    drag("span", "grow"),
    windowButtons(),
  );

  // ---- Tìm ảnh + tab ----
  const search = h("input", { type: "search", placeholder: live("Find a picture by name", "Tìm ảnh theo tên"), spellcheck: false, "aria-label": live("Find a picture", "Tìm ảnh") });
  search.addEventListener("input", () => ((page = "library"), paint()));
  const tab = (name: typeof page, image: IconName, text: Text) =>
    h("button", { class: "tab", role: "tab", onclick: () => ((page = name), paint()) }, icon(image, 17), h("span", {}, text));
  const tabs = { home: tab("home", "home", live("In use", "Đang dùng")), library: tab("library", "images", live("Pictures", "Thư viện")), sources: tab("sources", "globe", live("Sources", "Nguồn ảnh")) };

  // ---- Thanh bên ----
  const tool = (name: IconName, title: Text, run: () => void) => h("button", { class: "flat", title, onclick: run }, icon(name, 17));
  const tree = h("div", { class: "tree" });
  const sidebar = h(
    "aside",
    {},
    h(
      "div",
      { class: "pane-tools" },
      h("b", {}, live("Folders", "Thư mục")),
      tool("newFolder", live("Add folder", "Thêm thư mục"), () => void attempt(addFolder)),
      tool("refresh", live("Look for new pictures (F5)", "Quét lại ảnh (F5)"), () => void attempt(rescan)),
    ),
    tree,
  );
  const splitter = h("div", { class: "splitter" });
  splitter.addEventListener("pointerdown", (e) => {
    splitter.setPointerCapture(e.pointerId);
    const move = (ev: PointerEvent) => {
      store.settings.sidebarWidth = Math.max(170, Math.min(innerWidth * 0.5, ev.clientX));
      sidebar.style.width = `${store.settings.sidebarWidth}px`;
    };
    splitter.addEventListener("pointermove", move);
    splitter.addEventListener("lostpointercapture", () => (splitter.removeEventListener("pointermove", move), changed()), { once: true });
  });

  const home = homePage();
  const library = libraryPage();
  const sources = sourcesPage();
  const stats = h("div", { class: "stats" });
  const backdrop = h("div", { class: "backdrop" });
  document.body.append(
    backdrop,
    toolbar,
    h("div", { class: "bar-row" }, search, h("div", { class: "tabs", role: "tablist" }, tabs.home, tabs.library, tabs.sources), drag("div", "grow tail")),
    h("div", { class: "work" }, sidebar, splitter, h("div", { class: "center" }, updateBar, h("main", {}, home.el, library.el, sources.el), stats)),
  );

  // ---- Vẽ lại ----
  function node(target: View, name: IconName, text: string, count: number, props: Record<string, unknown> = {}) {
    const on = page === "library" && view === target;
    return h(
      "button",
      { ...props, class: `node${on ? " selected" : ""}${props.class ?? ""}`, onclick: () => ((view = target), (page = "library"), paint()) },
      icon(name, 17),
      h("span", {}, text),
      h("span", { class: "count" }, String(count)),
    );
  }

  function paintTree() {
    const images = allImages();
    const skipped = new Set(store.skipped);
    tree.replaceChildren(
      node("all", "images", tr("All pictures", "Tất cả ảnh"), images.length),
      ...store.library.map((f) => {
        const source = sourceOf(f.path);
        const remove: MenuItem = source
          ? { label: tr("Turn off this source", "Tắt nguồn này"), icon: "close", run: () => void setSource(source, false) }
          : { label: tr("Remove from list…", "Bỏ khỏi danh sách…"), icon: "trash", danger: true, run: () => void attempt(() => removeFolder(f.path)) };
        return node(f.path, source ? "globe" : "folder", source ? sourceName(source) : (f.path.split(/[\\/]/).filter(Boolean).pop() ?? f.path), f.images.length, {
          class: f.exists ? "" : " missing",
          title: f.exists ? f.path : tr(`${f.path}\nFolder not found`, `${f.path}\nKhông tìm thấy thư mục`),
          oncontextmenu: (e: MouseEvent) =>
            menu(e, [
              { label: tr("Open folder", "Mở thư mục"), icon: "folder", disabled: !f.exists, run: () => void reveal(f.path) },
              "-",
              remove,
            ]),
        });
      }),
      node("skipped", "skip", tr("Never picked", "Không chọn"), images.filter((i) => skipped.has(i.path)).length),
    );
  }

  function paintStats() {
    const part = (label: string, value: string) => h("span", {}, `${label} `, h("b", {}, value));
    stats.replaceChildren(
      part(tr("Pictures", "Số ảnh"), String(allImages().length)),
      part(tr("Changes at login", "Tự đổi khi mở máy"), store.env.autostart ? tr("on", "bật") : tr("off", "tắt")),
      ...(store.state.changedAt ? [part(tr("Last change", "Lần đổi gần nhất"), formatTime(store.state.changedAt))] : []),
    );
  }

  function paintBackdrop() {
    const { wallpaper } = store.state;
    backdrop.style.backgroundImage = wallpaper ? `url("${thumb(wallpaper, 960)}")` : "";
  }

  function paint() {
    paintBackdrop();
    if (view !== "all" && view !== "skipped" && !store.library.some((f) => f.path === view)) view = "all";
    tabs.home.classList.toggle("on", page === "home");
    tabs.library.classList.toggle("on", page === "library");
    tabs.sources.classList.toggle("on", page === "sources");
    home.el.hidden = page !== "home";
    library.el.hidden = page !== "library";
    sources.el.hidden = page !== "sources";
    if (page === "home") home.paint();
    else if (page === "library") library.paint(view, search.value);
    else sources.paint();
    paintTree();
    paintStats();
    sidebar.hidden = splitter.hidden = !store.settings.sidebar;
    sidebar.style.width = `${store.settings.sidebarWidth}px`;
  }

  function toggleSidebar() {
    store.settings.sidebar = !store.settings.sidebar;
    changed();
  }

  onChange(() => (applyAppearance(), paint()));
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => store.settings.theme === "auto" && changed());
  paint();

  addEventListener("keydown", (e) => {
    if (document.querySelector("dialog[open]")) return;
    const actions: Record<string, () => void> = {
      F5: () => void attempt(rescan),
      "Ctrl+KeyR": () => void shuffle("both"),
      "Ctrl+KeyO": () => void attempt(addFolder),
      "Ctrl+KeyB": toggleSidebar,
      "Ctrl+KeyF": () => search.select(),
    };
    const run = actions[`${e.ctrlKey ? "Ctrl+" : ""}${e.code}`];
    if (!run) return;
    e.preventDefault();
    run();
  });
  addEventListener("contextmenu", (e) => {
    if (!(e.target instanceof HTMLInputElement)) e.preventDefault();
  });
  void getCurrentWindow().onCloseRequested(() => flush());

  void api.onProgress(sources.progress);
  addEventListener("focus", () => void attempt(catchUp));
  // Ghi lại đường dẫn chương trình cho bộ hẹn giờ, phòng khi nó đã đổi chỗ.
  void syncDaily();
  setTimeout(() => void checkUpdates(false), 3000);
  await rescan();
}

/** Cửa sổ không có thanh tiêu đề của hệ thống nên tự vẽ ba nút này. */
function windowButtons() {
  const win = getCurrentWindow();
  const button = (name: IconName, title: Text, run: () => void) => h("button", { class: `win ${name}`, title, onclick: run }, icon(name, 16));
  const max = button("maximize", live("Maximize / restore", "Phóng to / thu lại"), () => void win.toggleMaximize());
  const sync = async () => {
    const full = (await win.isMaximized()) || (await win.isFullscreen());
    max.replaceChildren(icon(full ? "restore" : "maximize", 16));
    document.body.classList.toggle("floating", !full);
  };
  void win.onResized(() => void sync());
  void sync();
  // Không dùng data-tauri-drag-region: nó giao chuột cho trình quản lý cửa sổ ngay khi nhấn,
  // nên trên Linux cú nhấp thứ hai không bao giờ tới đây. Chỉ kéo khi chuột đã nhích đi.
  let from: { x: number; y: number } | null = null;
  const onDrag = (e: Event) => (e.target as Element).hasAttribute("data-drag");
  addEventListener("mousedown", (e) => (from = e.button === 0 && onDrag(e) ? { x: e.screenX, y: e.screenY } : null));
  addEventListener("mouseup", () => (from = null));
  addEventListener("mousemove", (e) => {
    if (!from || Math.hypot(e.screenX - from.x, e.screenY - from.y) < 4) return;
    from = null;
    void win.startDragging();
  });
  addEventListener("dblclick", (e) => onDrag(e) && void win.toggleMaximize());
  return h(
    "div",
    { class: "wins" },
    button("minimize", live("Minimize", "Thu nhỏ"), () => void win.minimize()),
    max,
    button("close", live("Close", "Đóng"), () => void win.close()),
  );
}

async function openSettings() {
  const lang = h("select", {}, h("option", { value: "en" }, "English"), h("option", { value: "vi" }, "Tiếng Việt"));
  lang.value = store.settings.lang;
  const appearance = appearanceFields();
  const auto = check(tr("Check for updates once a day", "Mỗi ngày tự kiểm tra bản mới"), store.settings.autoUpdate);
  const checkNow = h("button", { type: "button", onclick: () => void checkUpdates(true) }, tr("Check now", "Kiểm tra ngay"));
  const ok = await modal({
    title: tr("Settings", "Cài đặt"),
    ok: tr("Save", "Lưu"),
    body: [
      field(tr("Language", "Ngôn ngữ"), lang),
      ...appearance.fields,
      h("h3", {}, tr("Updates", "Cập nhật")),
      h("div", { class: "row-controls" }, auto.el, h("span", { class: "grow" }), checkNow),
    ],
    value: () => true,
  });
  if (!ok) return appearance.restore();
  store.settings.lang = lang.value as typeof store.settings.lang;
  store.settings.autoUpdate = auto.input.checked;
  changed();
}

function openHelp() {
  const rows: [string, string][] = [
    ["Ctrl+R", tr("Change both pictures now", "Đổi cả hai ảnh ngay")],
    ["Ctrl+O", tr("Add a picture folder", "Thêm thư mục ảnh")],
    ["Ctrl+F", tr("Find a picture", "Tìm ảnh")],
    ["Ctrl+B", tr("Show/hide the sidebar", "Ẩn/hiện thanh bên")],
    ["F5", tr("Look for new pictures", "Quét lại ảnh")],
    [tr("Right-click a picture", "Chuột phải vào ảnh"), tr("Set it as wallpaper or lock screen, or never pick it", "Đặt làm ảnh nền, ảnh khoá, hoặc không chọn ảnh đó nữa")],
    [tr("Right-click a folder", "Chuột phải vào thư mục"), tr("Open it or remove it from the list", "Mở, hoặc bỏ khỏi danh sách")],
  ];
  const tip = store.env.windows
    ? tr(
        "If the lock screen keeps showing Windows Spotlight, open Windows Settings → Personalization → Lock screen and choose Picture.",
        "Nếu màn hình khoá vẫn hiện Windows Spotlight, vào Settings → Personalization → Lock screen của Windows và chọn Picture.",
      )
    : tr(
        "The password screen right after power-on belongs to the system (GDM), so this app does not change it.",
        "Màn hình nhập mật khẩu ngay sau khi bật máy là của hệ thống (GDM), ứng dụng này không đổi ảnh ở đó.",
      );
  return modal({
    title: `Random Wallpaper ${store.env.version}`,
    ok: tr("Close", "Đóng"),
    cancel: false,
    body: [
      h("table", { class: "keys" }, ...rows.map(([k, v]) => h("tr", {}, h("th", {}, k), h("td", {}, v)))),
      h("p", {}, tr("Every picture is used once before any is repeated.", "Mỗi ảnh được dùng một lần rồi mới lặp lại.")),
      h("p", { class: "muted" }, tip),
    ],
    value: () => true,
  });
}

start().catch((e) => {
  document.body.append(h("pre", { class: "fatal" }, tr(`Random Wallpaper failed to start:\n${e}`, `Random Wallpaper không khởi động được:\n${e}`)));
});
