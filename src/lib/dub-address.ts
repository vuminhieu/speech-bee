/** Changes how one character calls others and himself, in the lines the user picked for him. */
import type { DubLine, TextSwap } from "@/lib/dubbing-api";
import { lineTextOf, undoSwaps, type DoneReplace } from "./dub-find.ts";

const WORDS = ["anh", "chị", "em", "cô", "chú", "bác", "cậu", "dì", "ông", "bà", "cháu", "con", "ngài", "bạn", "tôi", "tớ", "mình", "mày", "tao", "ta", "ngươi"].map((word) => word.normalize("NFC"));

/** After such a word "ông" is not the one who is spoken to: "ông ấy", "ông chủ". */
const OTHERS = /^\s+(?:ta|ấy|kia|chủ|nội|ngoại|trời|lão|già)(?!\p{L})/iu;
/** "ta" is mostly a part of "chúng ta", "ông ta" and "người ta". */
const PART_OF_TA = /(?:chúng|người|anh|chị|cô|chú|bác|cậu|dì|ông|bà)\s+$/iu;
/** Families and crowds, not people who are spoken to. */
const GROUPS = ["anh em", "chị em", "ông bà", "cô chú", "cô bác", "bà con", "bạn bè", "con cái", "con người"].map((group) => group.normalize("NFC"));
/** Where a capital letter does not mean a name. */
const SENTENCE_START = /(?:^|[.!?…:]["”’)\]]*\s+|(?:^|\s)[-–—]\s*|["“‘(\[])$/u;

export type AddressLinePart = "both" | "short" | "full";

/** A word in a line that could be changed. */
export interface AddressHit {
  /** Tells it from all others as long as the line stays as it is. */
  key: string;
  index: number;
  part: AddressLinePart;
  start: number;
  /** As it is written there. */
  found: string;
  /** What stands there afterwards. */
  replacement: string;
  /** False when it probably means somebody else. The user decides. */
  likely: boolean;
}

/** What is said now, in small letters, and what is to be said instead. */
export type AddressChange = readonly [from: string, to: string];

const tidy = (text: string) => text.normalize("NFC").trim().replace(/\s+/g, " ");
const isCapital = (text: string) => text[0] !== text[0].toLowerCase();
const isShouted = (text: string) => text.length > 1 && text === text.toUpperCase() && text !== text.toLowerCase();
const hasLettersOrDigits = (text: string) => /[\p{L}\p{N}]/u.test(text);

function isLikely(word: string, before: string, after: string): boolean {
  if (OTHERS.test(after) || (word === "ta" && PART_OF_TA.test(before))) return false;
  const around = GROUPS.some((group) => {
    const [first, second] = group.split(" ");
    const ends = (text: string, start: string) => new RegExp(`(?<!\\p{L})${start}\\s+$`, "iu").test(text);
    const starts = (text: string, next: string) => new RegExp(`^\\s+${next}(?!\\p{L})`, "iu").test(text);
    return (word === first && starts(after, second)) || (word === second && ends(before, first));
  });
  return !around;
}

function textForPart(line: DubLine, part: AddressLinePart): string {
  return (part === "short" ? (line.spoken ?? line.vi) : line.vi).normalize("NFC");
}

/** Every place in the picked lines where one of the words stands, scanning both shortened and full translations when they differ. */
export function addressHits(lines: readonly DubLine[], picked: ReadonlySet<number>, changes: readonly AddressChange[]): AddressHit[] {
  const wanted = new Map(changes.map(([from, to]) => [tidy(from).toLowerCase(), tidy(to)] as const).filter(([from]) => from !== ""));
  if (wanted.size === 0) return [];
  const escaped = [...wanted.keys()].sort((a, b) => b.length - a.length).map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  const pattern = new RegExp(`(?<!\\p{L})(?:${escaped.join("|")})(?!\\p{L})`, "giu");
  const hits: AddressHit[] = [];

  const scan = (index: number, part: AddressLinePart, raw: string) => {
    const text = raw.normalize("NFC");
    if (!text) return;
    for (const match of text.matchAll(pattern)) {
      const [found] = match;
      const before = text.slice(0, match.index);
      // "Anh" in the middle of a sentence is England, or somebody's name.
      if (isCapital(found) && !isShouted(found) && !SENTENCE_START.test(before)) continue;
      const word = found.toLowerCase();
      const to = wanted.get(word) ?? "";
      const replacement = isShouted(found) ? to.toUpperCase() : isCapital(found) ? to.charAt(0).toUpperCase() + to.slice(1) : to;
      hits.push({
        key: `${index}:${part}:${match.index}`,
        index,
        part,
        start: match.index,
        found,
        replacement,
        likely: isLikely(word, before, text.slice(match.index + found.length)),
      });
    }
  };

  for (const index of [...picked].sort((a, b) => a - b)) {
    const line = lines[index];
    if (!line) continue;
    if (line.spoken !== null && line.spoken !== line.vi) {
      scan(index, "short", line.spoken);
      scan(index, "full", line.vi);
    } else {
      scan(index, "both", line.vi);
    }
  }
  return hits;
}

/** The forms of address in the picked lines, the most frequent first. */
export function addressWords(lines: readonly DubLine[], picked: ReadonlySet<number>): { word: string; count: number }[] {
  const counts = new Map<string, number>();
  // Count per line without double-counting shortened lines, while still picking up words that appear only in `vi`.
  const all = addressHits(lines, picked, WORDS.map((word) => [word, ""]));
  const byLine = new Map<number, AddressHit[]>();
  for (const hit of all) {
    if (!hit.likely) continue;
    const list = byLine.get(hit.index);
    if (list) list.push(hit);
    else byLine.set(hit.index, [hit]);
  }
  for (const lineHits of byLine.values()) {
    const primary = lineHits.some((h) => h.part === "short") ? lineHits.filter((h) => h.part === "short") : lineHits;
    for (const hit of primary) {
      const word = hit.found.toLowerCase();
      counts.set(word, (counts.get(word) ?? 0) + 1);
    }
    // Include words that only appeared in the full translation of a shortened line.
    if (primary !== lineHits) {
      const seen = new Set(primary.map((h) => h.found.toLowerCase()));
      for (const hit of lineHits) {
        const word = hit.found.toLowerCase();
        if (!seen.has(word)) counts.set(word, (counts.get(word) ?? 0) + 1);
      }
    }
  }
  return [...counts].map(([word, count]) => ({ word, count })).sort((a, b) => b.count - a.count);
}

/** A piece of a line, with the hit when it is one. */
export type AddressPart = string | AddressHit;

/** Cuts one part of a line at its hits. */
export function addressParts(line: DubLine, hits: readonly AddressHit[], part: AddressLinePart = hits[0]?.part ?? "both"): AddressPart[] {
  const text = textForPart(line, part);
  const parts: AddressPart[] = [];
  let at = 0;
  for (const hit of hits) {
    if (hit.start > at) parts.push(text.slice(at, hit.start));
    parts.push(hit);
    at = hit.start + hit.found.length;
  }
  if (at < text.length) parts.push(text.slice(at));
  return parts;
}

/** All of them at once, so that "anh" and "em" can change places while preserving both full and shortened translations. */
export function changeAddress(lines: readonly DubLine[], hits: readonly AddressHit[]): TextSwap[] {
  return [...new Set(hits.map((hit) => hit.index))].flatMap((index) => {
    const line = lines[index];
    if (!line) return [];
    const own = hits.filter((hit) => hit.index === index);
    const applyPart = (part: AddressLinePart, partHits: readonly AddressHit[]): string | null => {
      const before = textForPart(line, part);
      // Changed since the user looked at it: then the places are not the same any more.
      if (partHits.some((hit) => before.slice(hit.start, hit.start + hit.found.length) !== hit.found)) return null;
      return addressParts(line, partHits, part).map((piece) => (typeof piece === "string" ? piece : piece.replacement)).join("").trim();
    };

    const bothHits = own.filter((h) => h.part === "both");
    const shortHits = own.filter((h) => h.part === "short");
    const fullHits = own.filter((h) => h.part === "full");

    let nextVi = line.vi;
    let nextSpoken = line.spoken;

    if (bothHits.length > 0) {
      const replaced = applyPart("both", bothHits);
      if (replaced === null) return [];
      nextVi = replaced;
      nextSpoken = line.spoken === null ? null : hasLettersOrDigits(replaced) ? replaced : null;
    } else {
      if (fullHits.length > 0) {
        const replaced = applyPart("full", fullHits);
        if (replaced === null) return [];
        nextVi = replaced;
      }
      if (shortHits.length > 0 && line.spoken !== null) {
        const replaced = applyPart("short", shortHits);
        if (replaced === null) return [];
        nextSpoken = hasLettersOrDigits(replaced) ? replaced : null;
      }
    }

    if (nextVi === line.vi && nextSpoken === line.spoken) return [];
    return [
      {
        index,
        start: line.start,
        end: line.end,
        expected: lineTextOf(line),
        next: { vi: nextVi, spoken: nextSpoken, edited: true },
      },
    ];
  });
}

/** Brings back what was there before (full `vi`, `spoken`, and `edited`), skipping lines changed or deleted since. */
export function undoAddress(done: DoneReplace, now: readonly DubLine[]): { swaps: TextSwap[]; gone: number } {
  return undoSwaps(done, now);
}
