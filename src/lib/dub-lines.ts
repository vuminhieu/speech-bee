/** What the dubbing table works out about its lines. */
import type { DubLine, LineChange, VideoAdds } from "@/lib/dubbing-api";
import { speechSeconds } from "./speech-estimate.ts";

/** Keep in step with `FASTEST` in `src-tauri/src/dubbing/fit.rs`. */
const FASTEST = 1.35;
/** Seconds a line may start early, less the silence kept before the next one. From the same file. */
const SPARE = 0.3 - 0.06;
/** From here on a line is pointed out. Measured with a talk of 33 minutes: it found every line that was reworded, and as many others. */
const TOO_LONG = 1.1;

/** Letters of a subtitle that can be read in a second. Keep in step with `CHARS_PER_SECOND` in `src-tauri/src/dubbing/subtitles.rs`. */
const READ_ALONG = 17;

/**
 * The lines as the video will have them. Without a voice that is the full translation while the original is said, like
 * `cues_for_original` in `src-tauri/src/dubbing/subtitles.rs`, whatever was read before.
 */
export function linesFor(adds: VideoAdds, lines: DubLine[], videoSeconds: number): DubLine[] {
  if (adds !== "subtitles") return lines;
  return lines.map((line, index) => {
    const read = Math.max(line.end, line.start + line.vi.length / READ_ALONG);
    const until = Math.max(line.start, Math.min(read, lines[index + 1]?.start ?? videoSeconds));
    return { ...line, spoken: null, placed: { at: line.start, until, speed: 1 } };
  });
}

/** The words that are read for a line. */
export const readText = (line: DubLine) => line.spoken ?? line.vi;

/** Same rule as `Line::needs_translation` in `src-tauri/src/dubbing/project.rs`. */
export const needsTranslation = (line: DubLine) => !line.vi && !line.skip && !line.edited && line.en !== "";

/** Guesses, before a line is read, whether it takes longer to say than there is time until the next one. */
export function mayBeTooLong(line: DubLine, next: DubLine | undefined): boolean {
  if (line.skip) return false;
  return speechSeconds(readText(line).length, 1) > TOO_LONG * ((next?.start ?? line.end) - line.start + SPARE);
}

/** Why a line deserves a look, or null. */
export function lineProblem(line: DubLine, readAloud = true): string | null {
  if (needsTranslation(line)) return "Chờ dịch lại";
  // Left empty on purpose: by the user, or because nobody speaks there.
  if (!line.vi) return line.edited || line.onlySounds ? null : readAloud ? "Chưa dịch được, đang giữ tiếng gốc" : "Chưa dịch được, không có phụ đề";
  if (line.skip) return null;
  if (line.oddWord && !line.edited && readText(line).normalize("NFC").includes(line.oddWord)) return `“${line.oddWord}” có vẻ không phải tiếng Việt, hãy xem lại`;
  if (line.onScreen && !line.edited) return `Phụ đề trong hình ghi khác: ${line.onScreen}`;
  if (!line.placed) return null;
  if (line.placed.speed >= FASTEST) return "Phải đọc rất nhanh, nên viết ngắn hơn";
  if (line.placed.at - line.start > 1) return `Đọc trễ ${(line.placed.at - line.start).toLocaleString("vi-VN", { maximumFractionDigits: 1 })} giây`;
  return null;
}

/** Was worded shorter than the full translation to fit. */
export const isShortened = (line: DubLine) => !line.skip && line.spoken !== null && line.spoken !== line.vi;

/** `removed` shows other lines instead: those the user deleted. */
export type LineFilter = "all" | "problems" | "shortened" | "long" | "removed";

/** `tooLong` is what `mayBeTooLong` said about the line. */
export function passes(line: DubLine, filter: LineFilter, tooLong = false): boolean {
  if (filter === "removed") return false;
  if (filter === "long") return tooLong;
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
