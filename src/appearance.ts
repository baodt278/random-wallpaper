import { h } from "./dom";
import { tr } from "./i18n";
import { changed, store } from "./store";
import { field } from "./ui";

export type Look = "classic" | "modern" | "flat" | "claude" | "glass" | "windows" | "ubuntu";

const looks: [Look, string, () => string][] = [
  ["classic", "Classic", () => tr("Like MobaXterm", "Giống MobaXterm")],
  ["modern", "Modern", () => tr("Rounded cards, soft shadows", "Bo tròn, đổ bóng nhẹ")],
  ["flat", "Flat", () => tr("Solid colors, no borders", "Màu phẳng, không viền")],
  ["claude", "Claude", () => tr("Warm and quiet", "Tông ấm, tối giản")],
  ["glass", "Glass", () => tr("Liquid glass over your wallpaper", "Kính lỏng, hắt màu ảnh nền")],
  ["windows", "Windows", () => tr("Like Windows 11", "Giống Windows 11")],
  ["ubuntu", "Ubuntu", () => tr("Like Ubuntu's own apps", "Giống ứng dụng của Ubuntu")],
];
/** For Glass, opacity is how thick the glass is. Choosing it lowers opacity so that the back shows through. */
const GLASS_OPACITY = 80;
/** One press of an arrow key. */
const STEP = 5;
const snap = (n: number) => Math.max(50, Math.min(100, Math.round(n / STEP) * STEP));

const mode = () => {
  const { theme } = store.settings;
  if (theme !== "auto") return theme;
  return matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
};

export function applyAppearance() {
  const root = document.documentElement;
  root.dataset.look = store.settings.look;
  root.dataset.mode = mode();
  root.style.setProperty("--alpha", `${store.settings.opacity}%`);
  root.toggleAttribute("data-translucent", store.settings.opacity < 100);
}

/** The look part of the settings. Every click shows on the real window at once; call `restore` when the user cancels. */
export function appearanceFields() {
  const s = store.settings;
  const before = { look: s.look, theme: s.theme, opacity: s.opacity };
  s.opacity = snap(s.opacity);
  const opacity = h("input", { type: "number", min: "50", max: "100", step: String(STEP), required: true });
  const cards = looks.map(([look, name, note]) =>
    h(
      "button",
      { type: "button", class: "look", title: note(), onclick: () => pick(look) },
      // The small sample uses the colours of that very look.
      h("div", { class: "swatch", "data-look": look }, h("i", { class: "sw-bar" }), h("i", { class: "sw-side" }), h("i", { class: "sw-shots" }, h("i"), h("i"), h("i"), h("i"))),
      h("b", {}, name),
    ),
  );
  const modeButton = (m: typeof s.theme, text: string) =>
    h("button", { type: "button", onclick: () => ((s.theme = m), show()) }, text);
  const modes = [
    modeButton("light", tr("Light", "Sáng")),
    modeButton("dark", tr("Dark", "Tối")),
    modeButton("auto", tr("Follow system", "Theo hệ thống")),
  ];
  const pick = (look: Look) => {
    if (look === "glass" && s.opacity === 100) s.opacity = GLASS_OPACITY;
    if (look !== "glass" && s.look === "glass" && s.opacity === GLASS_OPACITY) s.opacity = 100;
    s.look = look;
    show();
  };
  const paint = () => {
    cards.forEach((c, i) => {
      c.classList.toggle("on", looks[i][0] === s.look);
      (c.firstChild as HTMLElement).dataset.mode = mode();
    });
    modes.forEach((b, i) => b.classList.toggle("on", ["light", "dark", "auto"][i] === s.theme));
    opacity.value = String(s.opacity);
  };
  const show = () => (paint(), changed());
  opacity.addEventListener("input", () => {
    // Still typing (the 8 of 80): wait.
    const n = Number(opacity.value);
    if (n < 50 || n > 100) return;
    s.opacity = n;
    applyAppearance();
  });
  // Any other number typed by hand goes to the nearest step.
  opacity.addEventListener("change", () => {
    s.opacity = snap(Number(opacity.value) || before.opacity);
    show();
  });
  paint();
  return {
    fields: [
      h("div", { class: "looks" }, ...cards),
      field(tr("Mode", "Nền"), h("div", { class: "segments" }, ...modes)),
      field(tr("Opacity (%)", "Độ đục (%)"), opacity),
    ],
    restore: () => {
      Object.assign(s, before);
      changed();
    },
  };
}
