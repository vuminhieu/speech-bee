/** What the app says about a finished video it looked into once more. */
import type { Dubbing, VideoProblem } from "./dubbing-api.ts";
import { clock } from "./format.ts";

const SAID: Record<VideoProblem["fault"], string> = {
  unreadable: "Không mở được tệp video này",
  shorter: "Hình bị ngắn hơn video gốc",
  otherPicture: "Hình khác video gốc",
  otherSound: "Tiếng khác bản đã làm cho video này",
  lineMissing: "Không nghe thấy câu đọc",
};

/** For lists: "2 chỗ nên xem lại". */
export const watchText = (places: number) => `${places} chỗ nên xem lại`;

/** Of the newest finished video. Null when nobody looked into it, or it is gone. */
export const problemsOf = ({ exports, lastVideo }: Pick<Dubbing, "exports" | "lastVideo">): VideoProblem[] | null => exports.find(({ path }) => path === lastVideo)?.problems ?? null;

/** The newest finished video has something covered all the time, although the user wanted that only at times. */
export const isAlwaysCovered = ({ exports, lastVideo }: Pick<Dubbing, "exports" | "lastVideo">): boolean => exports.find(({ path }) => path === lastVideo)?.alwaysCovered ?? false;

export function describeProblem({ fault, from, until }: VideoProblem): { when: string; what: string } {
  const [start, end] = [clock(from), clock(until)];
  return { when: start === end ? start : `${start}–${end}`, what: SAID[fault] };
}

/** The line that is not heard, or null. Lines may have been changed since. */
export function lineOf({ fault, from, until }: VideoProblem, lines: Pick<Dubbing["lines"][number], "placed">[]): number | null {
  if (fault !== "lineMissing") return null;
  const at = lines.findIndex(({ placed }) => placed !== null && placed.at < until && placed.until > from);
  return at < 0 ? null : at;
}
