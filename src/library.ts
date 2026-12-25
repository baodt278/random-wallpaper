import { reveal, toggleSkip, useImage } from "./actions";
import { thumb, type Image } from "./api";
import { formatSize } from "./core";
import { h, icon } from "./dom";
import { tr } from "./i18n";
import { store } from "./store";
import { menu, modal, type MenuItem } from "./ui";

/** "all", "skipped" or the path of a folder. */
export type View = string;

export const allImages = () => store.library.flatMap((f) => f.images);

function select(view: View, query: string): Image[] {
  const skipped = new Set(store.skipped);
  const images =
    view === "all" ? allImages() : view === "skipped" ? allImages().filter((i) => skipped.has(i.path)) : (store.library.find((f) => f.path === view)?.images ?? []);
  const q = query.trim().toLowerCase();
  return q ? images.filter((i) => i.name.toLowerCase().includes(q)) : images;
}

function actions(image: Image): MenuItem[] {
  const skipped = store.skipped.includes(image.path);
  return [
    { label: tr("Set as wallpaper", "Đặt làm ảnh nền"), icon: "wallpaper", run: () => void useImage(image.path, "wallpaper") },
    { label: tr("Set as lock screen", "Đặt làm ảnh khoá"), icon: "lock", run: () => void useImage(image.path, "lock") },
    "-",
    { label: skipped ? tr("Use this picture again", "Dùng lại ảnh này") : tr("Never pick this picture", "Không bao giờ chọn ảnh này"), icon: "skip", run: () => toggleSkip(image.path) },
    { label: tr("Show in folder", "Mở thư mục chứa"), icon: "folder", run: () => void reveal(image.path) },
  ];
}

function preview(image: Image) {
  let close = () => {};
  const button = (cls: string, text: string, run: () => void) => h("button", { type: "button", class: cls, onclick: () => (close(), run()) }, text);
  const skipped = store.skipped.includes(image.path);
  void modal({
    title: image.name,
    wide: true,
    ok: tr("Close", "Đóng"),
    cancel: false,
    body: [
      h("div", { class: "screen" }, h("img", { src: thumb(image.path, 960), alt: "" })),
      h("p", { class: "muted pre" }, `${image.path} · ${formatSize(image.size)}`),
      h(
        "div",
        { class: "row-controls" },
        button("primary", tr("Set as wallpaper", "Đặt làm ảnh nền"), () => void useImage(image.path, "wallpaper")),
        button("primary", tr("Set as lock screen", "Đặt làm ảnh khoá"), () => void useImage(image.path, "lock")),
        h("span", { class: "grow" }),
        button("", skipped ? tr("Use again", "Dùng lại") : tr("Never pick", "Không chọn nữa"), () => toggleSkip(image.path)),
      ),
    ],
    value: () => true,
    bind: (f) => (close = f),
  });
}

export function libraryPage() {
  const grid = h("div", { class: "shots" });
  const empty = h("p", { class: "empty" });
  const el = h("div", { class: "page" }, grid, empty);
  let drawn = "";

  /** Rebuilds the grid only when the list changes, so that pictures do not flash on every click. */
  function paint(view: View, query: string) {
    const images = select(view, query);
    const key = JSON.stringify([images.map((i) => [i.path, i.modified])]);
    if (key !== drawn) {
      drawn = key;
      grid.replaceChildren(
        ...images.map((image) =>
          h(
            "button",
            { class: "shot", title: image.name, "data-path": image.path, onclick: () => preview(image), oncontextmenu: (e: MouseEvent) => menu(e, actions(image)) },
            h("div", { class: "frame" }, h("img", { loading: "lazy", decoding: "async", alt: "", src: `${thumb(image.path, 320)}&v=${image.modified}` }), h("span", { class: "badges" })),
            h("span", { class: "label" }, image.name),
          ),
        ),
      );
      el.scrollTop = 0;
    }
    const { wallpaper, lock } = store.state;
    const skipped = new Set(store.skipped);
    for (const shot of grid.children as HTMLCollectionOf<HTMLElement>) {
      const path = shot.dataset.path!;
      shot.classList.toggle("current", path === wallpaper || path === lock);
      shot.classList.toggle("skipped", skipped.has(path));
      shot.querySelector(".badges")!.replaceChildren(
        ...(path === wallpaper ? [icon("wallpaper")] : []),
        ...(path === lock ? [icon("lock")] : []),
        ...(skipped.has(path) ? [icon("skip")] : []),
      );
    }
    grid.hidden = !images.length;
    empty.hidden = !!images.length;
    empty.textContent = query.trim()
      ? tr("No picture matches.", "Không có ảnh nào khớp.")
      : view === "skipped"
        ? tr("Nothing here. Right-click a picture to stop it from being picked.", "Chưa có ảnh nào. Bấm chuột phải vào một ảnh để không chọn ảnh đó nữa.")
        : tr("No pictures in this folder.", "Không có ảnh nào trong thư mục này.");
  }
  return { el, paint };
}
