import assert from "node:assert/strict";
import { test } from "node:test";
import { bind, live, setLang, tr } from "../src/i18n.ts";

test("texts on the screen follow a change of language", () => {
  Object.assign(globalThis, { document: { documentElement: { lang: "" } } });
  const label = { text: "" };
  const save = live("Save", "Lưu");
  bind(label, (l) => (l.text = String(save)));
  assert.equal(label.text, "Save");
  assert.equal(setLang("vi"), true);
  assert.equal(label.text, "Lưu");
  assert.equal(tr("Close", "Đóng"), "Đóng");
  assert.equal(setLang("vi"), false);
});
