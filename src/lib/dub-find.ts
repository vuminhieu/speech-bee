/** Safe find, selective replace, and undo helpers for Vietnamese and original lines. */
import type { DubLine, LineText, TextSwap } from "@/lib/dubbing-api";
import { keysOf, placesOf } from "./dub-line-edit.ts";

export type FindIn = "vi" | "original";
export type Part = "both" | "short" | "full" | "original";

export interface Hit {
  key: string;
  index: number;
  part: Part;
  /** Offset in `text` (NFC-normalized). */
  start: number;
  /** Matched substring in `text` (NFC-normalized). */
  found: string;
  /** False when already inside an occurrence of `replacement` (e.g. Pete -> Peter). */
  likely: boolean;
  /** Full NFC-normalized text of the searched part. */
  text: string;
  /** 0-based order of this hit within its `(index, part)`. */
  order: number;
}

/** Explicit user overrides per hit key (`true` = enabled, `false` = disabled). */
export type HitChoices = ReadonlyMap<string, boolean>;

export interface SwapRecord {
  index: number;
  start: number;
  end: number;
  before: LineText;
  after: LineText;
}

export interface DoneReplace {
  /** Snapshot of `project.lines` right after the replacement succeeded. */
  lines: DubLine[];
  /** Lines that were actually swapped. */
  records: SwapRecord[];
}

export interface FindOptions {
  in: FindIn;
  matchCase: boolean;
  replacement: string;
}

const escapeRegex = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** Maximum characters accepted in the Find and Replace fields to prevent regex crashes and UI hangs. */
export const MAX_SEARCH_LENGTH = 1000;

/** Maximum replacement characters shown inline inside each search result preview row. */
export const MAX_PREVIEW_REPLACEMENT = 60;

/** Matches Rust's `char::is_alphanumeric` (Unicode `Alphabetic` or `Number`) used by `read_lines.rs` to skip unpronounceable lines. */
export const hasAlphanumeric = (text: string) => /[\p{Alphabetic}\p{Number}]/u.test(text);

export type UnreadableReason = "empty" | "unreadable";

/** Clamps a Find/Replace input string to `max` UTF-16 code units without splitting a surrogate pair. */
export function clampSearchText(raw: string, max = MAX_SEARCH_LENGTH): { text: string; truncated: boolean } {
  if (raw.length <= max) return { text: raw, truncated: false };
  let end = max;
  const last = raw.charCodeAt(end - 1);
  if (last >= 0xd800 && last <= 0xdbff) end--;
  return { text: raw.slice(0, end), truncated: true };
}

/** Handles Find/Replace text updates without clamping mid-IME composition so trailing text is not dropped. */
export function nextSearchText(
  raw: string,
  isComposing: boolean,
  max = MAX_SEARCH_LENGTH,
): { text: string; truncated: boolean } {
  if (isComposing) return { text: raw, truncated: raw.length > max };
  return clampSearchText(raw, max);
}

/** Truncates long replacement text in search previews without splitting a surrogate pair. */
export function previewReplacement(text: string, max = MAX_PREVIEW_REPLACEMENT): string {
  const clamped = clampSearchText(text, max);
  return clamped.truncated ? `${clamped.text}…` : clamped.text;
}

/** True when inserting `incoming` over `[selectionStart, selectionEnd)` in a single-line `<input>` would exceed `max`. */
export function willExceedSearchLimit(
  current: string,
  selectionStart: number | null,
  selectionEnd: number | null,
  incoming: string,
  max = MAX_SEARCH_LENGTH,
): boolean {
  const cleaned = incoming.replace(/[\r\n]+$/, "").replace(/\r\n|[\r\n]/g, " ");
  if (!cleaned) return false;
  const from = selectionStart ?? current.length;
  const to = selectionEnd ?? from;
  const selected = Math.max(0, to - from);
  return current.length - selected + cleaned.length > max;
}

/** True when `useDeferredValue` has not yet caught up with the user's latest Find or Replace text. */
export const isReplaceStale = (find: string, deferredFind: string, replacement: string, deferredReplacement: string): boolean =>
  find !== deferredFind || replacement !== deferredReplacement;

export const lineTextOf = (line: Pick<DubLine, "vi" | "spoken" | "edited">): LineText => ({
  vi: line.vi,
  spoken: line.spoken,
  edited: line.edited,
});

function matchRanges(text: string, needle: string, flags: string): [number, number][] {
  if (!needle) return [];
  const pattern = new RegExp(escapeRegex(needle), flags);
  const ranges: [number, number][] = [];
  for (const match of text.matchAll(pattern)) {
    ranges.push([match.index, match.index + match[0].length]);
  }
  return ranges;
}

/** Finds every match across `lines` (raw `project.lines`, not `linesFor`). */
export function findHits(lines: readonly DubLine[], find: string, options: FindOptions): Hit[] {
  const wanted = find.normalize("NFC");
  if (!wanted) return [];
  const flags = options.matchCase ? "gu" : "giu";
  const pattern = new RegExp(escapeRegex(wanted), flags);
  const rep = options.in === "vi" ? options.replacement.normalize("NFC") : "";
  const repContainsWanted =
    rep !== "" &&
    (options.matchCase
      ? rep !== wanted && rep.includes(wanted)
      : rep.toLowerCase() !== wanted.toLowerCase() && rep.toLowerCase().includes(wanted.toLowerCase()));

  const lineKeys = keysOf(lines);
  const hits: Hit[] = [];

  const scan = (index: number, part: Part, raw: string) => {
    const text = raw.normalize("NFC");
    if (!text) return;
    let repRanges: [number, number][] | null = null;
    let order = 0;
    for (const match of text.matchAll(pattern)) {
      const start = match.index;
      const found = match[0];
      let likely = true;
      if (repContainsWanted) {
        repRanges ??= matchRanges(text, rep, flags);
        likely = !repRanges.some(([from, to]) => from <= start && start + found.length <= to);
      }
      hits.push({
        key: `${lineKeys[index]}|${part}|${text}|${start}|${found.length}`,
        index,
        part,
        start,
        found,
        likely,
        text,
        order,
      });
      order++;
    }
  };

  for (let index = 0; index < lines.length; index++) {
    const line = lines[index];
    if (options.in === "original") {
      scan(index, "original", line.en);
    } else if (line.spoken !== null && line.spoken !== line.vi) {
      scan(index, "short", line.spoken);
      scan(index, "full", line.vi);
    } else {
      scan(index, "both", line.vi);
    }
  }
  return hits;
}

/** Whether `hit` is currently checked, respecting explicit user overrides over `hit.likely`. */
export const isHitEnabled = (hit: Hit, choices: HitChoices): boolean => choices.get(hit.key) ?? hit.likely;

/** Toggles one hit explicitly so later `hit.likely` changes never flip a disabled hit back on. */
export function toggleHitChoice(hit: Hit, choices: HitChoices): Map<string, boolean> {
  const next = new Map(choices);
  next.set(hit.key, !isHitEnabled(hit, choices));
  return next;
}

/** Enables or disables every hit in the current list. */
export function setAllHitChoices(hits: readonly Hit[], enabled: boolean): Map<string, boolean> {
  const next = new Map<string, boolean>();
  for (const hit of hits) {
    if (!enabled || !hit.likely) next.set(hit.key, enabled);
  }
  return next;
}

/**
 * When the replacement text changes, keeps explicit `false` choices (so manually unchecked hits stay off)
 * and drops `true` overrides (so the `Pete -> Peter` auto-uncheck rule still runs).
 */
export function choicesAfterReplacementChange(choices: HitChoices): Map<string, boolean> {
  const next = new Map<string, boolean>();
  for (const [key, enabled] of choices) {
    if (!enabled) next.set(key, false);
  }
  return next;
}

/** True when replacing with `replacement` would be a no-op identical to `find`. */
export function isSameFindAndReplace(find: string, replacement: string, matchCase: boolean, hits: readonly Hit[]): boolean {
  const a = find.normalize("NFC");
  const b = replacement.normalize("NFC");
  if (!a || a !== b) return false;
  return matchCase || hits.every((hit) => hit.found === b);
}

/** Applies a subset of hits belonging to the same `(index, part)` to `text` (NFC). */
export function applyHitsToText(text: string, hits: readonly Hit[], replacement: string): string {
  const rep = replacement.normalize("NFC");
  const sorted = [...hits].sort((a, b) => a.start - b.start);
  let out = "";
  let at = 0;
  for (const hit of sorted) {
    if (hit.start < at) continue;
    out += text.slice(at, hit.start) + rep;
    at = hit.start + hit.found.length;
  }
  return out + text.slice(at);
}

/** Builds `TextSwap[]` from the selected hits, keeping both `vi` and `spoken` intact on shortened lines. */
export function swapsFor(lines: readonly DubLine[], hits: readonly Hit[], replacement: string): TextSwap[] {
  const byLine = new Map<number, Hit[]>();
  for (const hit of hits) {
    if (hit.part === "original") continue;
    const list = byLine.get(hit.index);
    if (list) list.push(hit);
    else byLine.set(hit.index, [hit]);
  }

  const swaps: TextSwap[] = [];
  for (const [index, lineHits] of [...byLine.entries()].sort((a, b) => a[0] - b[0])) {
    const line = lines[index];
    if (!line) continue;
    const bothHits = lineHits.filter((hit) => hit.part === "both");
    const shortHits = lineHits.filter((hit) => hit.part === "short");
    const fullHits = lineHits.filter((hit) => hit.part === "full");

    let nextVi = line.vi;
    let nextSpoken = line.spoken;

    if (bothHits.length > 0) {
      const replaced = applyHitsToText(line.vi.normalize("NFC"), bothHits, replacement).trim();
      nextVi = replaced;
      nextSpoken = line.spoken === null ? null : hasAlphanumeric(replaced) ? replaced : null;
    } else {
      if (fullHits.length > 0) {
        nextVi = applyHitsToText(line.vi.normalize("NFC"), fullHits, replacement).trim();
      }
      if (shortHits.length > 0 && line.spoken !== null) {
        const replaced = applyHitsToText(line.spoken.normalize("NFC"), shortHits, replacement).trim();
        nextSpoken = hasAlphanumeric(replaced) ? replaced : null;
      }
    }

    // `read_lines.rs` skips any line whose `vi` has no alphanumeric characters, so clear `spoken` too to stay consistent.
    if (!hasAlphanumeric(nextVi)) nextSpoken = null;

    if (nextVi === line.vi && nextSpoken === line.spoken) continue;
    swaps.push({
      index,
      start: line.start,
      end: line.end,
      expected: lineTextOf(line),
      next: { vi: nextVi, spoken: nextSpoken, edited: true },
    });
  }
  return swaps;
}

/**
 * Reports whether replacing `lineHits` on `line` leaves it empty or unpronounceable (matching Rust `read_lines.rs`
 * when reading aloud, and `subtitles.rs` `cues_for_original` in Vietsub mode).
 */
export function unreadableReason(
  line: DubLine,
  lineHits: readonly Hit[],
  replacement: string,
  readAloud = true,
): UnreadableReason | null {
  if (readAloud ? hasAlphanumeric(replacement) : replacement.normalize("NFC").trim() !== "") return null;
  const swaps = swapsFor([line], lineHits.map((hit) => ({ ...hit, index: 0 })), replacement);
  if (swaps.length === 0) return null;
  const nextVi = swaps[0].next.vi;
  if (nextVi === "") return "empty";
  if (readAloud && !hasAlphanumeric(nextVi)) return "unreadable";
  return null;
}

/** True when replacing `lineHits` on `line` leaves nothing to read aloud (or no subtitle in Vietsub mode). */
export function emptiesLine(line: DubLine, lineHits: readonly Hit[], replacement: string, readAloud = true): boolean {
  return unreadableReason(line, lineHits, replacement, readAloud) !== null;
}

/** Remaps `swaps` computed against `shown` onto `now`, keeping `expected` so Rust skips lines that changed meanwhile. */
export function remapSwaps(shown: readonly DubLine[], swaps: readonly TextSwap[], now: readonly DubLine[]): { swaps: TextSwap[]; gone: number } {
  const places = placesOf(shown, now);
  const mapped: TextSwap[] = [];
  let gone = 0;
  for (const swap of swaps) {
    const place = places[swap.index];
    if (place === undefined) gone++;
    else mapped.push({ ...swap, index: place });
  }
  return { swaps: mapped, gone };
}

/** Builds undo `TextSwap[]` against the current lines, counting deleted/split/moved lines in `gone`. */
export function undoSwaps(done: DoneReplace, now: readonly DubLine[]): { swaps: TextSwap[]; gone: number } {
  const places = placesOf(done.lines, now);
  const swaps: TextSwap[] = [];
  let gone = 0;
  for (const record of done.records) {
    const place = places[record.index];
    if (place === undefined) {
      gone++;
      continue;
    }
    swaps.push({
      index: place,
      start: record.start,
      end: record.end,
      expected: record.after,
      next: record.before,
    });
  }
  return { swaps, gone };
}

/**
 * After replacing a single `hit`, transfers user choices for the remaining hits on the same `(index, part)`
 * onto their new keys so manual unchecked/checked choices survive a single-hit replacement.
 */
export function remapChoicesAfterSingle(
  beforeHits: readonly Hit[],
  replaced: Hit,
  afterHits: readonly Hit[],
  choices: HitChoices,
  replacement: string,
): Map<string, boolean> {
  const nextChoices = new Map(choices);
  const repLen = replacement.normalize("NFC").length;
  const sameBefore = beforeHits.filter((h) => h.index === replaced.index && h.part === replaced.part);
  const sameAfter = afterHits.filter((h) => h.index === replaced.index && h.part === replaced.part);

  // Keep pre-replace keys because each key embeds the line text: they cannot collide with the new text
  // and let Undo restore previously unchecked hits on the same line.

  const rawReplaced = applyHitsToText(replaced.text, [replaced], replacement);
  const leadingTrim = rawReplaced.length - rawReplaced.trimStart().length;
  const delta = repLen - replaced.found.length;

  const afterByStart = new Map(sameAfter.map((h) => [h.start, h]));
  for (const oldHit of sameBefore) {
    if (oldHit.key === replaced.key) continue;
    const expectedStart = (oldHit.start > replaced.start ? oldHit.start + delta : oldHit.start) - leadingTrim;
    const newHit = afterByStart.get(expectedStart);
    if (!newHit) continue;
    const explicit = choices.get(oldHit.key);
    if (explicit !== undefined) {
      nextChoices.set(newHit.key, explicit);
    } else if (oldHit.likely !== newHit.likely) {
      nextChoices.set(newHit.key, oldHit.likely);
    } else {
      nextChoices.delete(newHit.key);
    }
  }
  return nextChoices;
}

/** Slices compact context around a hit for display in the results list. */
export function hitContext(text: string, start: number, length: number, radius = 32): { before: string; after: string; cutBefore: boolean; cutAfter: boolean } {
  const from = Math.max(0, start - radius);
  const to = Math.min(text.length, start + length + radius);
  return {
    before: text.slice(from, start),
    after: text.slice(start + length, to),
    cutBefore: from > 0,
    cutAfter: to < text.length,
  };
}
