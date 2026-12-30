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

/** What tells one line from another. */
type Said = Pick<DubLine, "start" | "end" | "en" | "vi">;

/** From what is certain to what is likely: the words may have been changed a moment ago. */
const LIKENESS: ((line: Said, other: Said) => boolean)[] = [(line, other) => line.en === other.en && line.vi === other.vi, (line, other) => line.en === other.en, () => true];

/**
 * Where each of the `shown` lines is `now`. Their numbers may have changed since they were shown, because others were
 * deleted meanwhile. Undefined for those that are gone. All of them are looked at, so that none takes the place of another.
 */
export function placesOf(shown: readonly Said[], now: readonly Said[]): (number | undefined)[] {
  const timesOf = ({ start, end }: Said) => `${start} ${end}`;
  /** Those that no shown line was found for yet. */
  const free = new Map<string, number[]>();
  now.forEach((line, i) => free.set(timesOf(line), [...(free.get(timesOf(line)) ?? []), i]));
  const places = new Array<number | undefined>(shown.length).fill(undefined);
  for (const isLike of LIKENESS) {
    shown.forEach((line, index) => {
      const there = free.get(timesOf(line));
      const found = places[index] === undefined ? there?.find((i) => isLike(now[i], line)) : undefined;
      if (there === undefined || found === undefined) return;
      places[index] = found;
      there.splice(there.indexOf(found), 1);
    });
  }
  return places;
}

/** Where a line is `now` that others were deleted or came back. When it is gone itself, the next one that is there. */
export function movedTo(index: number, before: readonly Said[], now: readonly Said[]): number {
  return placesOf(before, now).slice(index).find((place) => place !== undefined) ?? now.length - 1;
}

/** A name for each line that stays the same when others are deleted, so that what is being typed stays with its line. */
export function keysOf(lines: readonly Said[]): string[] {
  const times = new Map<number, number>();
  return lines.map(({ start }) => {
    const before = times.get(start) ?? 0;
    times.set(start, before + 1);
    return `${start} ${before}`;
  });
}

/** The lines from one to another, for choosing several with Shift. `shown` are the numbers of those in the list. */
export const rangeShown = (shown: number[], from: number, to: number) => shown.filter((index) => Math.min(from, to) <= index && index <= Math.max(from, to));

/** True only for text typing fields whose value waits for blur before saving, excluding `<select>` and buttons. */
export function isTextFieldTarget(target: { tagName?: string; type?: string } | null | undefined): boolean {
  if (!target?.tagName) return false;
  const tag = target.tagName.toUpperCase();
  if (tag === "TEXTAREA") return true;
  if (tag !== "INPUT") return false;
  const type = (target.type ?? "text").toLowerCase();
  return type !== "checkbox" && type !== "radio" && type !== "button" && type !== "submit" && type !== "reset";
}
