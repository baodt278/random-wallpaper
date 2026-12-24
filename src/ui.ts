import { h, icon, type IconName } from "./dom";
import { tr } from "./i18n";

// ---- Thông báo ----

export function toast(text: string, kind: "info" | "error" = "info") {
  let host = document.querySelector(".toasts");
  if (!host) document.body.append((host = h("div", { class: "toasts" })));
  const el = h("div", { class: `toast ${kind}` }, text);
  el.addEventListener("click", () => el.remove());
  host.append(el);
  setTimeout(() => el.remove(), kind === "error" ? 9000 : 3500);
}

/** Chạy tác vụ, lỗi thì hiện thông báo thay vì nuốt mất. */
export async function attempt(f: () => Promise<unknown>): Promise<boolean> {
  try {
    await f();
    return true;
  } catch (e) {
    toast(String(e), "error");
    return false;
  }
}

// ---- Hộp thoại ----

interface ModalOptions<T> {
  title: string;
  body: Node[];
  ok?: string;
  danger?: boolean;
  wide?: boolean;
  /** false = chỉ có một nút đóng. */
  cancel?: boolean;
  /** Giá trị trả về khi bấm OK; trả undefined để giữ hộp thoại mở. */
  value: () => T | undefined;
  /** Cho phép đóng từ bên ngoài. */
  bind?: (close: () => void) => void;
}

export function modal<T>(o: ModalOptions<T>): Promise<T | null> {
  return new Promise((resolve) => {
    const before = document.activeElement as HTMLElement | null;
    const finish = (v: T | null) => {
      dialog.close();
      dialog.remove();
      before?.focus?.();
      resolve(v);
    };
    const form = h(
      "form",
      {
        onsubmit: (e: Event) => {
          e.preventDefault();
          const v = o.value();
          if (v !== undefined) finish(v);
        },
      },
      h(
        "header",
        {},
        o.title,
        h("button", { type: "button", class: "flat", title: tr("Close", "Đóng"), onclick: () => finish(null) }, icon("close")),
      ),
      h("div", { class: "modal-body" }, ...o.body),
      h(
        "footer",
        {},
        h("button", { type: "submit", class: o.danger ? "danger" : "primary" }, o.ok ?? "OK"),
        o.cancel !== false && h("button", { type: "button", onclick: () => finish(null) }, tr("Cancel", "Huỷ")),
      ),
    );
    const dialog = h("dialog", { class: o.wide ? "wide" : "" }, form);
    dialog.addEventListener("cancel", (e) => {
      e.preventDefault();
      finish(null);
    });
    document.body.append(dialog);
    dialog.showModal();
    const first =
      form.querySelector<HTMLElement>("[autofocus]") ??
      form.querySelector<HTMLElement>(".modal-body input, .modal-body select") ??
      // Thao tác không hoàn tác được thì trỏ sẵn vào nút Huỷ, tránh lỡ tay Enter.
      form.querySelector<HTMLElement>(o.danger ? "footer button[type=button]" : "footer button");
    first?.focus();
    o.bind?.(() => dialog.isConnected && finish(null));
  });
}

export const confirmBox = (title: string, text: string, ok = "OK", danger = false) =>
  modal({
    title,
    ok,
    danger,
    body: [h("p", { class: "pre" }, text)],
    value: () => true,
  }).then((v) => v === true);

export function askText(title: string, label: string, value = "", ok = "OK") {
  const input = h("input", { value, spellcheck: false });
  // Đổi tên file: chọn sẵn phần tên, chừa phần đuôi.
  const dot = value.lastIndexOf(".");
  setTimeout(() => input.setSelectionRange(0, dot > 0 ? dot : value.length));
  return modal({
    title,
    ok,
    body: [field(label, input)],
    value: () => input.value.trim() || undefined,
  });
}

export const field = (label: string, ...controls: Node[]) =>
  h("label", { class: "field" }, h("span", {}, label), h("div", { class: "row-controls" }, ...controls));

export function check(label: string, checked: boolean) {
  const input = h("input", { type: "checkbox", checked });
  return { input, el: h("label", { class: "check" }, input, label) };
}

// ---- Menu chuột phải ----

export type MenuItem =
  | { label: string; icon?: IconName; key?: string; danger?: boolean; disabled?: boolean; run: () => void }
  | "-";

/** Mở menu tại con trỏ, hoặc ngay dưới `anchor` nếu là menu của một nút. */
export function menu(e: MouseEvent, items: MenuItem[], anchor?: Element) {
  e.preventDefault();
  document.querySelector(".menu")?.remove();
  const el = h(
    "div",
    { class: "menu" },
    ...items.map((i) =>
      i === "-"
        ? h("hr")
        : h(
            "button",
            { class: i.danger ? "danger-text" : "", disabled: !!i.disabled, onclick: () => (close(), i.run()) },
            i.icon ? icon(i.icon) : h("span", { class: "icon", style: "width:16px" }),
            h("span", {}, i.label),
            i.key && h("kbd", {}, i.key),
          ),
    ),
  );
  // Tooltip của phần tử bên dưới sẽ hiện đè lên menu, nên tạm gỡ nó ra.
  const titled = (e.target as Element).closest<HTMLElement>("[title]");
  const title = titled?.title ?? "";
  if (titled) titled.title = "";
  const outside = (ev: Event) => {
    // Bấm vào menu làm phần tử đang focus nhận "blur"; chỉ đóng khi cả cửa sổ mất focus.
    if (ev.type === "blur" && ev.target !== window) return;
    if (ev instanceof KeyboardEvent ? ev.key === "Escape" : !el.contains(ev.target as Node)) close();
  };
  const close = () => {
    el.remove();
    if (titled) titled.title = title;
    for (const t of ["mousedown", "keydown", "blur", "wheel"]) removeEventListener(t, outside, true);
  };
  for (const t of ["mousedown", "keydown", "blur", "wheel"]) addEventListener(t, outside, true);
  document.body.append(el);
  const { width, height } = el.getBoundingClientRect();
  const box = anchor?.getBoundingClientRect();
  const [x, y] = box ? [box.left, box.bottom + 2] : [e.clientX, e.clientY];
  el.style.left = `${Math.max(4, Math.min(x, innerWidth - width - 4))}px`;
  el.style.top = `${Math.max(4, Math.min(y, innerHeight - height - 4))}px`;
}
