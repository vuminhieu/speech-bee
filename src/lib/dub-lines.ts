/** What the dubbing table works out about its lines. */
import type { DubLine, LineChange } from "@/lib/dubbing-api";

/** Keep in step with `FASTEST` in `src-tauri/src/dubbing/fit.rs`. */
const FASTEST = 1.35;

/** The words that are read for a line. */
export const readText = (line: DubLine) => line.spoken ?? line.vi;

/** Why a line deserves a look, or null. */
export function lineProblem(line: DubLine): string | null {
  // The user emptied it on purpose.
  if (!line.vi) return line.edited ? null : "Chưa dịch được, đang giữ tiếng gốc";
  if (line.skip || !line.placed) return null;
  if (line.placed.speed >= FASTEST) return "Phải đọc rất nhanh, nên viết ngắn hơn";
  if (line.placed.at - line.start > 1) return `Đọc trễ ${(line.placed.at - line.start).toLocaleString("vi-VN", { maximumFractionDigits: 1 })} giây`;
  return null;
}

/** Was worded shorter than the full translation to fit. */
export const isShortened = (line: DubLine) => !line.skip && line.spoken !== null && line.spoken !== line.vi;

export type LineFilter = "all" | "problems" | "shortened";

export function passes(line: DubLine, filter: LineFilter): boolean {
  if (filter === "problems") return lineProblem(line) !== null;
  return filter === "all" || isShortened(line);
}

/** When a line is heard: the reading once there is one, otherwise the original voice. */
export const timeOf = (line: DubLine) => (line.placed ? { from: line.placed.at, to: line.placed.until } : { from: line.start, to: line.end });

/** The Vietnamese words heard at a time of the video, or null. */
export function subtitleAt(lines: DubLine[], seconds: number): string | null {
  // A reading may start a little before its line, or after the next one began.
  const near = lineAt(lines, seconds);
  const found = lines.slice(Math.max(0, near - 2), near + 2).find((line) => !line.skip && timeOf(line).from <= seconds && seconds < timeOf(line).to);
  return found ? readText(found) || null : null;
}

/** The line being spoken at a time of the video, -1 before the first one. */
export function lineAt(lines: DubLine[], seconds: number): number {
  let [low, high] = [0, lines.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if (lines[middle].start <= seconds) low = middle + 1;
    else high = middle;
  }
  return low - 1;
}

export interface Replacement {
  changes: LineChange[];
  /** How often the text was found. */
  count: number;
}

/** Replaces text in everything that is read. Accents match however they were typed. */
export function replaceAll(lines: DubLine[], find: string, replacement: string, matchCase: boolean): Replacement {
  const wanted = find.normalize("NFC");
  if (!wanted) return { changes: [], count: 0 };
  const pattern = new RegExp(wanted.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), matchCase ? "gu" : "giu");
  let count = 0;
  const changes = lines.flatMap((line, index) => {
    const before = readText(line).normalize("NFC");
    const vi = before.replace(pattern, () => {
      count++;
      return replacement.normalize("NFC");
    });
    return vi === before ? [] : [{ index, vi }];
  });
  return { changes, count };
}
