import { getCurrentWindow } from "@tauri-apps/api/window";
import { h, icon, type IconName } from "./dom";
import { live, type Text } from "./i18n";

/** The window has no title bar of the system, so it draws its own three buttons and moves itself. */
export function windowButtons() {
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
  // Not data-tauri-drag-region: it hands the mouse to the window manager on the first press, so on Linux
  // a second click never arrives here. Start moving only once the mouse has really moved.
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
