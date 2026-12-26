/**
 * What dubbed videos and the episodes of a film are called. `src-tauri/src/dubbing/video_names.rs` writes the files by the
 * same rules, and both are checked with `src-tauri/tests/fixtures/video-names.json`.
 */

/** Names of devices, which no file can have. */
const RESERVED = /^(CON|PRN|AUX|NUL|(COM|LPT)[1-9¹²³])$/i;

/** A name that Windows takes, to be followed by more, such as ` (tiếng Việt).mp4`. Null when nothing of it is left. */
export function safeFileName(name: string): string | null {
  const spaced = name.replace(/[<>:"/\\|?*\p{Cc}\p{White_Space}]+/gu, " ").replace(/^ /, "");
  // Letters with accents typed apart look the same, but would be another file.
  const safe = spaced.normalize("NFC").replace(/[. ]+$/, "");
  // Windows only looks at what is before the first dot.
  const first = safe.split(".")[0].trimEnd();
  return (RESERVED.test(first) ? `${first}_${safe.slice(first.length)}` : safe) || null;
}

/** An episode is kept as `7`, as `7-8` when a video has several, or as `7.5` when it is between two others. */
const EPISODE = /^([0-9]{1,4})(?:([-.])([0-9]{1,4}))?$/;

/** How an episode that was typed is kept. Null when it is not one. */
export function episodeFrom(typed: string): string | null {
  const [, first, sign, second] = EPISODE.exec(typed.trim()) ?? [];
  if (first === undefined) return null;
  if (sign === "-") return Number(first) < Number(second) ? `${Number(first)}-${Number(second)}` : null;
  return sign && Number(second) > 0 ? `${Number(first)}.${second}` : `${Number(first)}`;
}

/** First and last number. */
function range(episode: string): [number, number] {
  const [first, last = first] = episode.split("-").map(Number);
  return [first, last];
}

/** Both have the same part of the film. */
export function clashes(a: string, b: string): boolean {
  if (a.includes(".") || b.includes(".")) return a === b;
  const [[first, last], [otherFirst, otherLast]] = [range(a), range(b)];
  return first <= otherLast && otherFirst <= last;
}

export function compareEpisodes(a: string, b: string): number {
  const [[first, last], [otherFirst, otherLast]] = [range(a), range(b)];
  return first - otherFirst || last - otherLast;
}

/** How many digits numbers of a film with these episodes get, so that files are sorted right everywhere. */
export const digitsFor = (episodes: string[]) => Math.max(2, ...episodes.map((episode) => `${Math.floor(range(episode)[1])}`.length));

/** `Đường Về - Tập 07` */
export function episodeTitle(film: string, episode: string, digits: number): string {
  // What is after a dot is no number of its own.
  return `${film} - Tập ${episode.replace(/(?<![.\d])\d+/g, (number) => number.padStart(digits, "0"))}`;
}
