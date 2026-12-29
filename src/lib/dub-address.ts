/** Changes how one character calls others and himself, in the lines the user picked for him. */
import type { DubLine, LineChange } from "@/lib/dubbing-api";
import { placesOf } from "./dub-line-edit.ts";
import { readText } from "./dub-lines.ts";

const WORDS = ["anh", "chị", "em", "cô", "chú", "bác", "cậu", "dì", "ông", "bà", "cháu", "con", "ngài", "bạn", "tôi", "tớ", "mình", "mày", "tao", "ta", "ngươi"].map((word) => word.normalize("NFC"));

/** After such a word "ông" is not the one who is spoken to: "ông ấy", "ông chủ". */
const OTHERS = /^\s+(?:ta|ấy|kia|chủ|nội|ngoại|trời|lão|già)(?!\p{L})/iu;
/** "ta" is mostly a part of "chúng ta", "ông ta" and "người ta". */
const PART_OF_TA = /(?:chúng|người|anh|chị|cô|chú|bác|cậu|dì|ông|bà)\s+$/iu;
/** Families and crowds, not people who are spoken to. */
const GROUPS = ["anh em", "chị em", "ông bà", "cô chú", "cô bác", "bà con", "bạn bè", "con cái", "con người"].map((group) => group.normalize("NFC"));
/** Where a capital letter does not mean a name. */
const SENTENCE_START = /(?:^|[.!?…:]["”’)\]]*\s+|(?:^|\s)[-–—]\s*|["“‘(\[])$/u;

/** A word in a line that could be changed. */
export interface AddressHit {
  /** Tells it from all others as long as the line stays as it is. */
  key: string;
  index: number;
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

/** Every place in the picked lines where one of the words stands, in the order they are read. */
export function addressHits(lines: readonly DubLine[], picked: ReadonlySet<number>, changes: readonly AddressChange[]): AddressHit[] {
  const wanted = new Map(changes.map(([from, to]) => [tidy(from).toLowerCase(), tidy(to)] as const).filter(([from]) => from !== ""));
  if (wanted.size === 0) return [];
  const escaped = [...wanted.keys()].sort((a, b) => b.length - a.length).map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  const pattern = new RegExp(`(?<!\\p{L})(?:${escaped.join("|")})(?!\\p{L})`, "giu");
  const hits: AddressHit[] = [];
  for (const index of [...picked].sort((a, b) => a - b)) {
    if (!lines[index]) continue;
    const text = readText(lines[index]).normalize("NFC");
    for (const match of text.matchAll(pattern)) {
      const [found] = match;
      const before = text.slice(0, match.index);
      // "Anh" in the middle of a sentence is England, or somebody's name.
      if (isCapital(found) && !isShouted(found) && !SENTENCE_START.test(before)) continue;
      const word = found.toLowerCase();
      const to = wanted.get(word) ?? "";
      const replacement = isShouted(found) ? to.toUpperCase() : isCapital(found) ? to.charAt(0).toUpperCase() + to.slice(1) : to;
      hits.push({ key: `${index}:${match.index}`, index, start: match.index, found, replacement, likely: isLikely(word, before, text.slice(match.index + found.length)) });
    }
  }
  return hits;
}

/** The forms of address in the picked lines, the most frequent first. */
export function addressWords(lines: readonly DubLine[], picked: ReadonlySet<number>): { word: string; count: number }[] {
  const counts = new Map<string, number>();
  for (const hit of addressHits(lines, picked, WORDS.map((word) => [word, ""]))) {
    const word = hit.found.toLowerCase();
    if (hit.likely) counts.set(word, (counts.get(word) ?? 0) + 1);
  }
  return [...counts].map(([word, count]) => ({ word, count })).sort((a, b) => b.count - a.count);
}

/** A piece of a line, with the hit when it is one. */
export type AddressPart = string | AddressHit;

/** Cuts a line at its hits. */
export function addressParts(line: DubLine, hits: readonly AddressHit[]): AddressPart[] {
  const text = readText(line).normalize("NFC");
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

/** All of them at once, so that "anh" and "em" can change places. */
export function changeAddress(lines: readonly DubLine[], hits: readonly AddressHit[]): LineChange[] {
  return [...new Set(hits.map((hit) => hit.index))].flatMap((index) => {
    const own = hits.filter((hit) => hit.index === index);
    const before = readText(lines[index]).normalize("NFC");
    // Changed since the user looked at it: then the places are not the same any more.
    if (own.some((hit) => before.slice(hit.start, hit.start + hit.found.length) !== hit.found)) return [];
    const vi = addressParts(lines[index], own).map((part) => (typeof part === "string" ? part : part.replacement)).join("");
    return vi === before ? [] : [{ index, vi }];
  });
}

/** Brings back what was there before, but not over what the user wrote since. */
export function undoAddress(before: readonly DubLine[], done: readonly LineChange[], now: readonly DubLine[]): LineChange[] {
  // Others may have been deleted since, so they are not always where they were.
  const left = before.map((line, index) => ({ ...line, vi: done.find((change) => change.index === index)?.vi ?? line.vi }));
  const places = placesOf(left, now);
  return done.flatMap(({ index, vi }) => {
    const place = places[index];
    return place !== undefined && readText(now[place]) === vi ? [{ index: place, vi: readText(before[index]) }] : [];
  });
}
