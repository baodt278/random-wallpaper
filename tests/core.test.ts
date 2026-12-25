import assert from "node:assert/strict";
import { test } from "node:test";
import { fileName, formatSize, formatTime, isUpdateCheckDue } from "../src/core.ts";

test("sizes are short and keep one decimal only when small", () => {
  assert.equal(formatSize(0), "0 B");
  assert.equal(formatSize(1023), "1023 B");
  assert.equal(formatSize(1536), "1.5 KB");
  assert.equal(formatSize(20 * 1024 * 1024), "20 MB");
});

test("times are written in the time zone of the computer", () => {
  assert.equal(formatTime(new Date(2026, 0, 5, 7, 3).getTime() / 1000), "2026-01-05 07:03");
});

test("updates are looked for once a day", () => {
  const day = 24 * 3600 * 1000;
  assert.equal(isUpdateCheckDue(0, 100 * day), true);
  assert.equal(isUpdateCheckDue(day, 2 * day - 1), false);
  assert.equal(isUpdateCheckDue(day, 2 * day), true);
});

test("a file name comes out of paths from both systems", () => {
  assert.equal(fileName("/usr/share/backgrounds/a b.jpg"), "a b.jpg");
  assert.equal(fileName("C:\\Windows\\Web\\Wallpaper\\img0.jpg"), "img0.jpg");
});

test("a clock that was set back does not stop the search for updates", () => {
  const day = 24 * 3600 * 1000;
  assert.equal(isUpdateCheckDue(5 * day, day), true);
});
