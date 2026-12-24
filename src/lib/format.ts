/** 75.4 -> "1:15" */
export function clock(seconds: number): string {
  const whole = Math.floor(seconds);
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

/** 4.234 -> "4,2 giây" */
export function duration(seconds: number): string {
  return `${seconds.toLocaleString("vi-VN", { maximumFractionDigits: 1 })} giây`;
}

/** 12921389 -> "13 MB" */
export function fileSize(bytes: number): string {
  return `${Math.max(1, Math.round(bytes / 1e6)).toLocaleString("vi-VN")} MB`;
}

/** Last path part without its extension, for Windows and macOS paths. */
export function baseName(path: string): string {
  const file = path.split(/[\\/]/).pop() ?? path;
  return file.replace(/\.[^.]+$/, "");
}

/** The beginning of a text, for labels: whole documents would slow the window down. */
export function excerpt(text: string): string {
  const start = text.slice(0, 200).replace(/\s+/g, " ").trim();
  return text.length > 200 ? `${start}…` : start;
}

/** Rust commands reject with a plain message string. */
export function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** "Minh Đức - Xin chào các bạn - 14h05.wav", safe as a file name on Windows and macOS. */
export function speechFileName(voiceName: string, text: string, createdAt: Date): string {
  const words = text.trim().split(/\s+/).slice(0, 6).join(" ").slice(0, 50);
  const time = `${createdAt.getHours()}h${String(createdAt.getMinutes()).padStart(2, "0")}`;
  const name = [voiceName, words, time].join(" - ");
  return `${name.replace(/[\\/:*?"<>|\p{Cc}]/gu, " ").replace(/\s+/g, " ")}.wav`;
}
