import { bind, Live } from "./i18n";

type Child = Node | string | Live | null | undefined | false;

/** Tạo phần tử. Chuỗi luôn vào dạng text node nên tên file không thể chèn HTML. */
export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Record<string, unknown> = {},
  ...kids: Child[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === false) continue;
    if (k === "class") el.className = v as string;
    else if (k === "style") el.style.cssText = v as string;
    else if (k.startsWith("on")) el.addEventListener(k.slice(2), v as EventListener);
    else if (v instanceof Live) bind(el, (e) => (k in e ? ((e as Record<string, unknown>)[k] = String(v)) : e.setAttribute(k, String(v))));
    else if (k in el) (el as Record<string, unknown>)[k] = v;
    else el.setAttribute(k, String(v));
  }
  for (const c of kids) {
    if (c instanceof Live) {
      const text = document.createTextNode("");
      bind(text, (t) => (t.data = String(c)));
      el.append(text);
    } else if (c) el.append(c);
  }
  return el;
}

const stroke = (d: string) =>
  `<path d="${d}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`;

const ICONS = {
  shuffle: `<circle cx="12" cy="12" r="10" fill="#e95420"/><path d="M6 9h1.800c3.600 0 3 6 7 6H18m0 0l-2-2m2 2l-2 2M6 15h1.800c1.100 0 1.800-.6 2.400-1.300M13 10.300c.5-.8 1.100-1.300 2.200-1.300H18m0 0l-2-2m2 2l-2 2" fill="none" stroke="#fff" stroke-width="1.700" stroke-linecap="round" stroke-linejoin="round"/>`,
  wallpaper: `<path d="M9 21h6M12 17v4" stroke="#64748b" stroke-width="2" stroke-linecap="round"/><rect x="2" y="3" width="20" height="15" rx="2" fill="#1f2937"/><rect x="3.500" y="4.500" width="17" height="12" rx="1" fill="#bfdbfe"/><circle cx="16.500" cy="8" r="1.700" fill="#f59e0b"/><path d="M3.500 15.500l5-5.500 4 4.500 2.500-2.500 5.500 4.500h-16a1 1 0 01-1-1z" fill="#16a34a"/>`,
  lock: `<path d="M7.500 11V8a4.500 4.500 0 019 0v3" fill="none" stroke="#64748b" stroke-width="2.400"/><rect x="4" y="10.500" width="16" height="11.500" rx="2" fill="#f59e0b"/><circle cx="12" cy="15.300" r="1.700" fill="#7c2d12"/><path d="M12 16v2.700" stroke="#7c2d12" stroke-width="1.800" stroke-linecap="round"/>`,
  addFolder: `<path d="M2 5.500A1.500 1.500 0 013.500 4H9l2 2.500h8.500A1.500 1.500 0 0121 8v9.500a1.500 1.500 0 01-1.500 1.500h-16A1.500 1.500 0 012 17.500z" fill="#fbbf24"/><path d="M2 9h19v8.500a1.500 1.500 0 01-1.500 1.500h-16A1.500 1.500 0 012 17.500z" fill="#fcd34d"/><circle cx="18" cy="17" r="5" fill="#16a34a"/><path d="M18 14.500v5M15.500 17h5" stroke="#fff" stroke-width="1.800" stroke-linecap="round"/>`,
  globe: `<circle cx="12" cy="12" r="10" fill="#0d9488"/><path d="M2.500 12h19M12 2.500c-5.500 5.500-5.500 13.500 0 19M12 2.500c5.500 5.500 5.500 13.500 0 19" fill="none" stroke="#fff" stroke-width="1.500"/>`,
  images: `<rect x="5" y="3" width="17" height="13" rx="2" fill="#93c5fd"/><rect x="2" y="7" width="17" height="14" rx="2" fill="#2563eb"/><rect x="3.500" y="8.500" width="14" height="11" rx="1" fill="#dbeafe"/><path d="M3.500 18.500l4-4.500 3.500 4 2-2 4.500 3.500h-13a1 1 0 01-1-1z" fill="#16a34a"/>`,
  skip: `<circle cx="12" cy="12" r="8.800" fill="none" stroke="#dc2626" stroke-width="2.400"/><path d="M6 6l12 12" stroke="#dc2626" stroke-width="2.400"/>`,
  sidebar: `<rect x="2" y="4" width="20" height="16" rx="2" fill="#e2e8f0" stroke="#64748b"/><rect x="3" y="5" width="6.500" height="14" fill="#38bdf8"/>`,
  settings: `<circle cx="12" cy="12" r="6" fill="none" stroke="#64748b" stroke-width="4.500"/><path d="M12 1.500v4M12 18.500v4M1.500 12h4M18.500 12h4M4.600 4.600l2.800 2.800M16.600 16.600l2.800 2.800M4.600 19.400l2.800-2.800M16.600 7.400l2.800-2.800" stroke="#64748b" stroke-width="3"/>`,
  help: `<circle cx="12" cy="12" r="10" fill="#2563eb"/><path d="M9.200 9.300a2.900 2.900 0 115 2c-1 .9-2.100 1.400-2.100 2.900" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="17.500" r="1.300" fill="#fff"/>`,
  home: `<path d="M3 11l9-8 9 8v9a1 1 0 01-1 1h-5v-6H9v6H4a1 1 0 01-1-1z" fill="#e95420"/>`,
  folder: `<path d="M2 6.500A1.500 1.500 0 013.500 5H9l2 2.500h9.500A1.500 1.500 0 0122 9v9.500a1.500 1.500 0 01-1.500 1.500h-17A1.500 1.500 0 012 18.500z" fill="#fbbf24"/><path d="M2 10h20v8.500a1.500 1.500 0 01-1.500 1.500h-17A1.500 1.500 0 012 18.500z" fill="#fcd34d"/>`,
  refresh: stroke("M20 11a8 8 0 10-2 6m2-12v6h-6"),
  newFolder: stroke("M3 7a1 1 0 011-1h5l2 2h8a1 1 0 011 1v9a1 1 0 01-1 1H4a1 1 0 01-1-1zM12 10.500v5M9.500 13h5"),
  trash: stroke("M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"),
  eye: stroke("M2 12s4-7 10-7 10 7 10 7-4 7-10 7-10-7-10-7zM12 9a3 3 0 100 6 3 3 0 000-6z"),
  minimize: stroke("M7 12h10"),
  maximize: stroke("M7 7h10v10H7z"),
  restore: stroke("M6 9.500h8.500V18H6zM9.500 9.500V6H18v8.500h-3.500"),
  close: stroke("M6 6l12 12M18 6L6 18"),
};
export type IconName = keyof typeof ICONS;

export function icon(name: IconName, size = 16): HTMLElement {
  const el = h("span", { class: "icon", style: `width:${size}px;height:${size}px` });
  el.innerHTML = `<svg viewBox="0 0 24 24" width="${size}" height="${size}">${ICONS[name]}</svg>`;
  return el;
}

export function formatSize(n: number): string {
  if (n < 1024) return `${n} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let i = -1;
  do {
    n /= 1024;
    i++;
  } while (n >= 1024 && i < units.length - 1);
  return `${n.toFixed(n < 10 ? 1 : 0)} ${units[i]}`;
}

export function formatTime(seconds: number): string {
  const d = new Date(seconds * 1000);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}
