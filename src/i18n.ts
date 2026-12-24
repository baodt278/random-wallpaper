export type Lang = "en" | "vi";
let current: Lang = "en";

/** Câu chữ dựng một lần rồi hiện mãi (thanh công cụ, nút…), cần đổi theo khi đổi ngôn ngữ. */
export class Live {
  constructor(
    private en: string,
    private vi: string,
  ) {}
  toString() {
    return current === "vi" ? this.vi : this.en;
  }
}
export type Text = string | Live;

/** Dùng cho chữ dựng lại mỗi lần hiện: menu, hộp thoại, thông báo. */
export const tr = (en: string, vi: string) => (current === "vi" ? vi : en);
export const live = (en: string, vi: string) => new Live(en, vi);

const bound = new Set<{ ref: WeakRef<object>; apply: (target: never) => void }>();

/** Đặt chữ ngay và đặt lại mỗi khi đổi ngôn ngữ, chừng nào phần tử còn tồn tại. */
export function bind<T extends object>(target: T, apply: (target: T) => void) {
  apply(target);
  bound.add({ ref: new WeakRef(target), apply });
}

/** Trả về true nếu ngôn ngữ thực sự thay đổi. */
export function setLang(lang: Lang): boolean {
  if (lang === current) return false;
  current = lang;
  document.documentElement.lang = lang;
  for (const b of bound) {
    const target = b.ref.deref();
    if (target) b.apply(target as never);
    else bound.delete(b);
  }
  return true;
}
