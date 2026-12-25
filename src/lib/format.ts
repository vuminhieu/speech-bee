/** 75.4 -> "1:15", 6785 -> "1:53:05" */
export function clock(seconds: number): string {
  const whole = Math.floor(seconds);
  const [hours, minutes] = [Math.floor(whole / 3600), Math.floor(whole / 60) % 60];
  const rest = String(whole % 60).padStart(2, "0");
  return hours > 0 ? `${hours}:${String(minutes).padStart(2, "0")}:${rest}` : `${minutes}:${rest}`;
}

/** 4.234 -> "4,2 giây" */
export function duration(seconds: number): string {
  return `${seconds.toLocaleString("vi-VN", { maximumFractionDigits: 1 })} giây`;
}

/** 2100 -> "2 KB", 12921389 -> "12 MB", 6210000000 -> "5,8 GB". Counted as Windows does, so that it matches Explorer. */
export function fileSize(bytes: number): string {
  if (bytes >= 2 ** 30) return `${(bytes / 2 ** 30).toLocaleString("vi-VN", { maximumFractionDigits: 1 })} GB`;
  const [size, unit] = bytes >= 2 ** 20 ? [bytes / 2 ** 20, "MB"] : [bytes / 2 ** 10, "KB"];
  return `${Math.max(1, Math.round(size)).toLocaleString("vi-VN")} ${unit}`;
}

/** 0.429 -> 42. Rounded down, so that 100 means finished. */
export const percent = (share: number) => Math.floor(share * 100);

/** Last path part, for Windows and macOS paths. */
export const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path;

/** Last path part without its extension. */
export function baseName(path: string): string {
  return fileName(path).replace(/\.[^.]+$/, "");
}

/** Today "14:05", this year "23/12 14:05", before "23/12/2025". */
export function shortTime(milliseconds: number, now = new Date()): string {
  const date = new Date(milliseconds);
  const two = (n: number) => String(n).padStart(2, "0");
  const [time, day] = [`${two(date.getHours())}:${two(date.getMinutes())}`, `${two(date.getDate())}/${two(date.getMonth() + 1)}`];
  if (date.getFullYear() !== now.getFullYear()) return `${day}/${date.getFullYear()}`;
  return date.toDateString() === now.toDateString() ? time : `${day} ${time}`;
}

/** Keep in step with `excerpt` in `src-tauri/src/saved/mod.rs`. The beginning of a text, for labels: whole documents would slow the window down. */
export function excerpt(text: string): string {
  const start = text.slice(0, 200).replace(/\s+/g, " ").trim();
  return text.length > 200 ? `${start}…` : start;
}

/** Rust commands reject with a plain message string. */
export function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Without what Windows and macOS do not allow in file names. */
export const safeFileName = (name: string) => name.replace(/[\\/:*?"<>|\p{Cc}]/gu, " ").replace(/\s+/g, " ").trim();

/** "Minh Đức - Xin chào các bạn - 14h05.wav" */
export function speechFileName(voiceName: string, text: string, createdAt: Date): string {
  const words = text.trim().split(/\s+/).slice(0, 6).join(" ").slice(0, 50);
  const time = `${createdAt.getHours()}h${String(createdAt.getMinutes()).padStart(2, "0")}`;
  return `${safeFileName([voiceName, words, time].join(" - "))}.wav`;
}
