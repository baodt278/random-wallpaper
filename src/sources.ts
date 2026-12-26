import { addSource, download, removeSource, setSource, syncDaily } from "./actions";
import type { Progress, Source } from "./api";
import { formatSize, formatTime } from "./core";
import { h, icon } from "./dom";
import { tr } from "./i18n";
import { changed, sourceFolder, sourceOf, store } from "./store";
import { attempt, check, field, modal } from "./ui";

interface Builtin {
  id: string;
  name: string;
  note: () => string;
  /** When set, the person can type a topic. */
  topic?: string;
}

export const builtins: Builtin[] = [
  { id: "bing", name: "Bing", note: () => tr("A new landscape every day", "Mỗi ngày một ảnh phong cảnh mới") },
  { id: "spotlight", name: "Windows Spotlight", note: () => tr("The pictures of the Windows lock screen", "Ảnh trên màn hình khoá của Windows") },
  { id: "unsplash", name: "Unsplash", note: () => tr("Photos by independent photographers, through Picsum", "Ảnh của các nhiếp ảnh gia, lấy qua Picsum") },
  { id: "wikimedia", name: "Wikimedia Commons", note: () => tr("Featured pictures chosen by the community", "Ảnh chọn lọc do cộng đồng bình chọn"), topic: "bird, castle, mountain…" },
  { id: "wallhaven", name: "Wallhaven", note: () => tr("A huge wallpaper collection", "Kho hình nền rất lớn"), topic: "mountain, space, city…" },
  { id: "nasa", name: "NASA", note: () => tr("Space, planets and Earth from above", "Vũ trụ, hành tinh và Trái Đất nhìn từ trên cao"), topic: "nebula, moon, aurora…" },
];

/** How many pictures each source can keep. */
const LIMITS = [10, 20, 30, 50, 100];

export const sourceName = (s: Source) => builtins.find((b) => b.id === s.id)?.name ?? s.name;

/** The progress bar of a source that is downloading. */
function progressBar(id: string) {
  const fill = h("i");
  const text = h("small", { class: "muted" });
  const el = h("div", { class: "progress", "data-progress": id, role: "progressbar", "aria-valuemin": "0", "aria-valuemax": "100" }, h("div", { class: "bar" }, fill), text);
  const set = (p: Progress | null) => {
    fill.style.width = `${p?.percent ?? 0}%`;
    el.setAttribute("aria-valuenow", String(p?.percent ?? 0));
    text.textContent = p ? tr(`${p.done}/${p.total} pictures, ${p.percent}%`, `${p.done}/${p.total} ảnh, ${p.percent}%`) : tr("Looking for pictures…", "Đang tìm ảnh…");
  };
  set(store.progress.get(id) ?? null);
  return { el, set };
}

async function openAdd() {
  const name = h("input", { placeholder: tr("My feed", "Nguồn của tôi"), maxLength: 60, spellcheck: false });
  const url = h("input", { type: "url", required: true, pattern: "https?://.+", placeholder: "https://example.com/feed.xml", spellcheck: false });
  const ok = await modal({
    title: tr("Add a source", "Thêm nguồn ảnh"),
    ok: tr("Add", "Thêm"),
    wide: true,
    body: [
      field(tr("Address", "Địa chỉ"), url),
      field(tr("Name", "Tên"), name),
      h("p", { class: "muted" }, tr("Paste the address of one of these:", "Dán địa chỉ của một trong các loại sau:")),
      h(
        "ul",
        { class: "muted" },
        h("li", {}, tr("an RSS feed or a JSON API with links to pictures", "RSS, hoặc API trả về JSON có link ảnh")),
        h("li", {}, tr("a web page that links to large pictures", "trang web có link tới ảnh lớn")),
        h("li", {}, tr("a link that opens a picture directly, such as https://picsum.photos/3840/2160", "link mở ra ảnh luôn, ví dụ https://picsum.photos/3840/2160")),
      ),
      h("p", { class: "muted" }, tr("Only landscape JPG and PNG pictures at least 1280 pixels wide are kept.", "App chỉ giữ ảnh JPG, PNG nằm ngang, rộng từ 1280 điểm ảnh.")),
    ],
    value: () => true,
  });
  if (!ok) return;
  const address = url.value.trim();
  await addSource(name.value.trim() || new URL(address).hostname, address);
}

export function sourcesPage() {
  const el = h("div", { class: "page home" });
  const bars = new Map<string, (p: Progress) => void>();

  function row(s: Source) {
    const builtin = builtins.find((b) => b.id === s.id);
    const toggle = check(sourceName(s), s.on);
    toggle.input.disabled = store.downloading;
    toggle.input.addEventListener("change", () => void setSource(s, toggle.input.checked));
    toggle.el.classList.add("name");

    const topic = h("input", { value: s.topic, disabled: store.downloading, placeholder: builtin?.topic ?? "", "aria-label": tr("Topic", "Chủ đề"), title: tr("Topic, in English. Leave empty for anything.", "Chủ đề, bằng tiếng Anh. Để trống là ảnh bất kỳ."), spellcheck: false, maxLength: 80 });
    topic.addEventListener("change", () => ((s.topic = topic.value.trim()), void download(s.id)));

    const { at, error } = store.online.sources[s.id] ?? { at: 0, error: null };
    const count = store.library.find((f) => f.path === sourceFolder(s.id))?.images.length ?? 0;
    const status = !s.on
      ? ""
      : error
        ? error
        : at
          ? tr(`${count} pictures, updated ${formatTime(at)}`, `${count} ảnh, tải lúc ${formatTime(at)}`)
          : "";
    const loading = store.progress.has(s.id);
    const bar = loading ? progressBar(s.id) : null;
    if (bar) bars.set(s.id, bar.set);
    return h(
      "div",
      { class: "source" },
      toggle.el,
      h("span", { class: "muted about", title: builtin ? "" : s.url }, builtin ? builtin.note() : s.url),
      s.on && builtin?.topic && topic,
      bar ? bar.el : h("small", { class: error && s.on ? "error-text" : "muted" }, status),
      !builtin && h("button", { class: "flat", disabled: store.downloading, title: tr("Remove this source", "Xoá nguồn này"), onclick: () => void attempt(() => removeSource(s)) }, icon("trash", 17)),
    );
  }

  /** Touches only the bar of that source instead of drawing the whole page again. */
  function progress(p: Progress) {
    if (!store.progress.has(p.id)) return;
    store.progress.set(p.id, p);
    bars.get(p.id)?.(p);
  }

  function paint() {
    bars.clear();
    const s = store.settings;
    const any = store.sources.some((x) => x.on);
    const from = (value: typeof s.pickFrom, text: string, title: string) =>
      h("button", { class: s.pickFrom === value ? "on" : "", disabled: !any, title, onclick: () => ((s.pickFrom = value), changed()) }, text);
    const when = (value: typeof s.refresh, text: string, title: string) =>
      h("button", { class: s.refresh === value ? "on" : "", disabled: !any, title, onclick: () => ((s.refresh = value), changed(), void syncDaily()) }, text);
    const limit = (n: number) =>
      h("button", { class: s.keepPerSource === n ? "on" : "", disabled: !any, title: tr(`At most ${n} pictures from each source. Applied at the next download.`, `Tối đa ${n} ảnh cho mỗi nguồn. Áp dụng từ lần tải tiếp theo.`), onclick: () => ((s.keepPerSource = n), changed()) }, String(n));
    const downloaded = store.library.filter((f) => sourceOf(f.path)).flatMap((f) => f.images);
    const size = formatSize(downloaded.reduce((sum, i) => sum + i.size, 0));
    const once = check(tr("Delete web pictures after use and never download them again", "Xoá ảnh từ mạng sau khi dùng, không tải lại"), s.deleteUsed);
    once.input.disabled = !any;
    once.input.addEventListener("change", () => ((s.deleteUsed = once.input.checked), changed()));
    const custom = store.sources.filter((x) => !builtins.some((b) => b.id === x.id));
    el.replaceChildren(
      h(
        "div",
        { class: "options first" },
        h("h2", {}, tr("Free pictures from the web", "Ảnh miễn phí trên mạng")),
        h("p", { class: "muted" }, tr("Downloaded ahead of time, so changing pictures never waits for the network. The pictures belong to their authors: use them only as your own wallpaper.", "Ảnh được tải sẵn về máy nên lúc đổi ảnh không phải chờ mạng. Ảnh thuộc về tác giả, chỉ nên dùng làm hình nền cá nhân.")),
        ...builtins.map((b) => row(store.sources.find((x) => x.id === b.id)!)),
      ),
      h(
        "div",
        { class: "options" },
        h("h2", {}, tr("Your own sources", "Nguồn bạn thêm")),
        ...(custom.length ? custom.map(row) : [h("p", { class: "muted" }, tr("None yet. Add an RSS feed, a JSON API or a web page with pictures.", "Chưa có. Bạn có thể thêm RSS, API JSON hoặc trang web có ảnh."))]),
        h("div", { class: "row-controls" }, h("button", { disabled: store.downloading, onclick: () => void attempt(openAdd) }, tr("Add source…", "Thêm nguồn…"))),
      ),
      h(
        "div",
        { class: "options" },
        h(
          "div",
          { class: "source" },
          h("span", { class: "caption" }, tr("Pick from", "Bốc ảnh từ")),
          h(
            "div",
            { class: "segments" },
            from("mix", tr("Mix", "Trộn cả hai"), tr("Your pictures and web pictures get equal chances", "Ảnh trên máy và ảnh từ mạng có cơ hội ngang nhau")),
            from("local", tr("My folders", "Ảnh trên máy"), tr("Only pictures from your folders", "Chỉ ảnh trong các thư mục của bạn")),
            from("web", tr("Web", "Ảnh từ mạng"), tr("Only downloaded pictures", "Chỉ ảnh tải từ mạng")),
          ),
        ),
        h(
          "div",
          { class: "source" },
          h("span", { class: "caption" }, tr("Get new pictures", "Tải ảnh mới")),
          h(
            "div",
            { class: "segments" },
            when("daily", tr("Every day", "Mỗi ngày"), tr("Once a day in the background, even if you do not log in again", "Mỗi ngày một lần ở chế độ nền, kể cả khi bạn không đăng nhập lại")),
            when("login", tr("When I log in", "Khi mở máy"), tr("Only right after you log in", "Chỉ ngay sau khi bạn đăng nhập")),
            when("manual", tr("Only when I ask", "Chỉ khi tôi bấm"), tr("Only with the button on the right", "Chỉ khi bấm nút bên phải")),
          ),
          h("span", { class: "grow" }),
          h("button", { class: "primary", disabled: !any || store.downloading, onclick: () => void download() }, store.downloading ? tr("Downloading…", "Đang tải…") : tr("Download now", "Tải ngay")),
        ),
        h(
          "div",
          { class: "source" },
          h("span", { class: "caption" }, tr("Each source keeps", "Mỗi nguồn giữ")),
          h("div", { class: "segments" }, ...LIMITS.map(limit)),
          any && h("span", { class: "muted" }, tr(`Now ${downloaded.length} pictures in all, ${size}`, `Đang có tất cả ${downloaded.length} ảnh, ${size}`)),
        ),
        once.el,
        s.deleteUsed &&
          h("p", { class: "muted sub" }, tr("A picture goes when the next shuffle replaces it. To keep one, copy it to a folder of your own: pictures there are never deleted. Downloads only fill each source up to the number above.", "Ảnh bị xoá khi lần đổi ảnh sau thay ảnh khác. Muốn giữ ảnh nào thì chép ra thư mục của bạn, ảnh ở đó không bao giờ bị xoá. App chỉ tải bù cho đủ số ảnh ở trên.")),
      ),
    );
  }
  return { el, paint, progress };
}
