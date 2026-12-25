/** Plain calculations: no window, no page, no network, so tests can run them directly. */

const DAY_MS = 24 * 3600 * 1000;

export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let i = 0;
  while (value >= 1024 && i < units.length - 1) {
    value /= 1024;
    i++;
  }
  return `${value.toFixed(value < 10 ? 1 : 0)} ${units[i]}`;
}

/** Seconds since 1970 as the local date and time. */
export function formatTime(seconds: number): string {
  const d = new Date(seconds * 1000);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}

/** Once a day. A clock that was set back must not stop the checks for good. */
export const isUpdateCheckDue = (lastMs: number, nowMs: number) => nowMs < lastMs || nowMs - lastMs >= DAY_MS;

/** The last part of a path, on Ubuntu and on Windows. */
export const fileName = (path: string) => path.split(/[\\/]/).pop()!;
