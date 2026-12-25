export type Lang = "en" | "vi";
let current: Lang = "en";

/** A text made once that stays on the screen (toolbar, buttons) and has to follow a change of language. */
export class Live {
  private readonly en: string;
  private readonly vi: string;
  constructor(en: string, vi: string) {
    this.en = en;
    this.vi = vi;
  }
  toString() {
    return current === "vi" ? this.vi : this.en;
  }
}
export type Text = string | Live;

/** For texts made anew each time they show: menus, dialogs, messages. */
export const tr = (en: string, vi: string) => (current === "vi" ? vi : en);
export const live = (en: string, vi: string) => new Live(en, vi);

const bound = new Set<{ ref: WeakRef<object>; apply: (target: never) => void }>();

/** Sets the text now and again whenever the language changes, for as long as the target exists. */
export function bind<T extends object>(target: T, apply: (target: T) => void) {
  apply(target);
  bound.add({ ref: new WeakRef(target), apply });
}

/** True when the language really changed. */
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
