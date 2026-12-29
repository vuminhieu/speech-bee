/** Cutting lines in two, the times they are said at, and which ones are meant when some are deleted. */
import type { DubLine } from "@/lib/dubbing-api";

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

/** What tells one line from another. The translation does not: it may have been saved a moment ago. */
type Said = Pick<DubLine, "start" | "end" | "en">;

/**
 * Where the `wanted` lines are now, in order. Their numbers may have changed since they were shown, because others were
 * deleted meanwhile. Those that are gone are left out.
 */
export function indicesOf(lines: Said[], wanted: Said[]): number[] {
  const found = new Set<number>();
  const find = (isMeant: (line: Said, meant: Said) => boolean, meant: Said) => {
    const index = lines.findIndex((line, i) => !found.has(i) && line.start === meant.start && line.end === meant.end && isMeant(line, meant));
    if (index >= 0) found.add(index);
    return index >= 0;
  };
  // First those that are certain, so that no other line takes their place.
  const others = wanted.filter((meant) => !find((line, { en }) => line.en === en, meant));
  for (const meant of others) find(() => true, meant);
  return [...found].sort((a, b) => a - b);
}

/** The lines from one to another, for choosing several with Shift. `shown` are the numbers of those in the list. */
export const rangeShown = (shown: number[], from: number, to: number) => shown.filter((index) => Math.min(from, to) <= index && index <= Math.max(from, to));

/** The number of a line after the `removed` ones are gone. */
export const indexAfterRemoval = (index: number, removed: number[]) => index - removed.filter((gone) => gone < index).length;
