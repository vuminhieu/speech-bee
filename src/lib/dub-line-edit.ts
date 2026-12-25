/** Cutting lines in two, and the times they are said at. */

/** Where a line can be cut: after each word but the last. `at` counts characters as Rust does, which knows no halves of them. */
export function cuts(text: string): { word: string; at: number }[] {
  const found: { word: string; at: number }[] = [];
  let at = 0;
  for (const part of text.match(/\S+\s*/gu) ?? []) {
    at += [...part].length;
    found.push({ word: part.trimEnd(), at });
  }
  return found;
}

/** 62.34 -> "1:02,3" */
export function exactTime(seconds: number): string {
  const tenths = Math.round(seconds * 10);
  const [hours, minutes] = [Math.floor(tenths / 36000), Math.floor(tenths / 600) % 60];
  const rest = `${String(Math.floor(tenths / 10) % 60).padStart(2, "0")},${tenths % 10}`;
  return hours > 0 ? `${hours}:${String(minutes).padStart(2, "0")}:${rest}` : `${minutes}:${rest}`;
}

/** "1:02,3", "62.3" or "1:00:05" in seconds, or null when it is no time. */
export function parseTime(text: string): number | null {
  const parts = text.trim().replace(",", ".").split(":");
  if (parts.length > 3 || parts.some((part, i) => !(i === parts.length - 1 ? /^\d+(\.\d+)?$/ : /^\d+$/).test(part))) return null;
  return parts.reduce((sum, part) => sum * 60 + Number(part), 0);
}

/** All numbers between two, for choosing several with Shift. */
export const between = (a: number, b: number) => Array.from({ length: Math.abs(a - b) + 1 }, (_, i) => Math.min(a, b) + i);
