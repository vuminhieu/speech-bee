/** Reads from the names of video files which episodes they are. Whatever is not sure is left to the user. */
import { baseName, fileName } from "./format.ts";
import { clashes, episodeFrom } from "./video-names.ts";

// No letter or number right before or after. `\b` would only know English letters, and take "_" for one.
const START = "(?<![\\p{L}\\p{N}])";
const END = "(?![\\p{L}\\p{N}])";
const anywhere = (pattern: string) => new RegExp(START + pattern + END, "giu");

/** Numbers that tell about the file, not about the film. */
const FILE_FACTS = [
  /\[[0-9a-f]{8}\]/gi,
  anywhere("\\d{3,4}x\\d{3,4}"),
  anywhere("\\d{3,4}[pi]"),
  anywhere("[248]k"),
  anywhere("[xh][. ]?26[45]"),
  anywhere("(?:8|10|12)[- ]?bits?"),
  anywhere("\\d{2,3}[ .]?fps"),
  anywhere("(?:aac|ddp?|e?ac3|dts|flac|truehd|opus)[. ]?\\d[. ]\\d"),
  anywhere("[257]\\.1"),
];
const withoutFileFacts = (name: string) => FILE_FACTS.reduce((left, fact) => left.replace(fact, " "), name.normalize("NFC"));

/** More in one video are not likely. `Tập 05-40` rather means the fifth of forty. */
const MOST_IN_ONE = 5;

/** Where it is written that a number is an episode. The first number, and the last one when there are several. */
const MARKED = [
  anywhere("s\\d{1,2}[ ._-]*ep?(\\d{1,4})(?:-?ep?(\\d{1,4})|-(\\d{1,4}))?(?:v\\d)?"),
  anywhere("\\d{1,2}x(\\d{2,3})"),
  anywhere("(?:ep?|(?:episodes?|eps?|tập|tap)[ ._#-]*)(\\d{1,4}(?:\\.\\d(?!\\d))?)(?:-(?:ep?)?(\\d{1,4}))?(?:v\\d)?"),
  // "全40集" and "40集全" are how many there are.
  /(?<![全共\d-])第?(\d{1,4})(?:-(\d{1,4}))?[集话話回](?!全)/gu,
];

function toEpisode(first: string, last: string | undefined): string | null {
  if (last === undefined) return episodeFrom(first);
  return Number(last) - Number(first) < MOST_IN_ONE ? episodeFrom(`${first}-${last}`) : null;
}

/** Undefined when no number is marked, null when it is not clear which one. */
function markedEpisode(name: string): string | null | undefined {
  const found: (string | null)[] = [];
  let left = name;
  for (const pattern of MARKED) {
    found.push(...[...left.matchAll(pattern)].map(([, first, ...last]) => toEpisode(first, last.find((number) => number !== undefined))));
    // The end of "S01E01-E02" looks like a mark of its own.
    left = left.replace(pattern, " ");
  }
  return new Set(found).size > 1 ? null : found[0];
}

const seasonOf = (name: string) => /(?<![\p{L}\p{N}])s(\d{1,2})[ ._-]*ep?\d/iu.exec(name)?.[1];

const NUMBER = /(?<!\d)\d{1,3}\.\d(?!\d)|(?<!\d)\d{1,3}-\d{1,3}(?!\d)|\d+/g;
const isYear = (number: string) => /^(19|20)\d\d$/.test(number);

interface Candidate {
  index: number;
  number: string;
  /** What is after the number. */
  rest: string;
}

/** Takes the number in which names differ that begin alike. */
function differingNumbers(names: string[]): (string | null)[] {
  const groups = new Map<string, Candidate[]>();
  names.forEach((name, index) => {
    const plain = name.toLowerCase().replace(/[\s_]+/g, " ").trim();
    for (const { 0: number, index: at } of plain.matchAll(NUMBER)) {
      const start = plain.slice(0, at);
      groups.set(start, [...(groups.get(start) ?? []), { index, number, rest: plain.slice(at + number.length).trim() }]);
    }
  });
  const found: (string | null)[] = names.map(() => null);
  const sizes = names.map(() => 0);
  for (const group of groups.values()) {
    const isAlike = group.every(({ rest }) => rest === group[0].rest);
    // Two films with a number in front and nothing else in common are no series.
    if (group.length < (isAlike ? 2 : 3) || group.some(({ number }) => isYear(number))) continue;
    const episodes = group.map(({ number }) => toEpisode(...(number.split("-") as [string, string | undefined])));
    const areSure = episodes.every((episode, i) => episode !== null && !episodes.slice(0, i).some((other) => other !== null && clashes(episode, other)));
    // "Phim 1 05" and "Phim 2 05", or "1.1" and "1.2": a season comes first.
    const areSeasons = (isAlike && /^[ ._-]*\d/.test(group[0].rest)) || group.every(({ number }) => number.includes("."));
    if (!areSure || areSeasons) continue;
    group.forEach(({ index }, i) => {
      if (group.length <= sizes[index]) return;
      [found[index], sizes[index]] = [episodes[i], group.length];
    });
  }
  return found;
}

/** The episode of each file, as `episodeFrom` keeps it, or null where it is not sure. Paths may be given too. */
export function episodesOf(files: string[]): (string | null)[] {
  const names = files.map((file) => withoutFileFacts(baseName(file)));
  const seasons = names.map(seasonOf).map((season) => (season === undefined ? null : Number(season)));
  const count = (season: number | null) => seasons.filter((other) => other === season).length;
  const known = [...new Set(seasons.filter((season) => season !== null))];
  // Each season starts at 1 again, but they would be one film.
  const main = known.sort((a, b) => count(b) - count(a) || a - b)[0];
  const marked = names.map(markedEpisode);
  const unmarked = names.flatMap((_, i) => (marked[i] === undefined ? [i] : []));
  const differing = differingNumbers(unmarked.map((i) => names[i]));
  return names.map((name, i) => {
    if (seasons[i] !== null && seasons[i] !== main) return null;
    if (marked[i] !== undefined) return marked[i];
    // A name that is only a number needs no others to compare with.
    const alone = /^\s*(\d{1,3})\s*$/.exec(name)?.[1];
    return differing[unmarked.indexOf(i)] ?? (alone === undefined ? null : episodeFrom(alone));
  });
}

/** Folders that say nothing about what is in them. */
const ANY_FOLDER = /^(?:[a-z]:|downloads?|desktop|videos?|movies?|films?|phim|tải xuống|\d+|(?:season|phần|mùa) ?\d+)?$/iu;
/** From here on a name only tells about the file. */
const FACTS_START = /(?<![\p{L}\p{N}])(?:(?:19|20)\d\d|\d{3,4}[pi]|4k|web-?(?:dl|rip)|blu-?ray|b[dr]-?rip|hdtv|x26[45])(?![\p{L}\p{N}])/iu;

function readable(name: string): string {
  const plain = name.normalize("NFC").replace(/\[[^\]]*\]/g, " ");
  const facts = plain.search(FACTS_START);
  // A film may be called "2012".
  const film = facts > 0 && /[\p{L}\p{N}]/u.test(plain.slice(0, facts)) ? plain.slice(0, facts) : plain;
  return film.replace(/[._\s]+/g, " ").replace(/^[\s-]+|[\s(-]+$/g, "");
}

function commonStart(names: string[]): string {
  const [first, ...others] = names;
  let length = 0;
  while (length < first.length && others.every((name) => name[length] === first[length])) length++;
  // Back to where a word or number ends in all of them.
  const isInside = (name: string) => length > 0 && /[\p{L}\p{N}]{2}/u.test(name.slice(length - 1, length + 1));
  while (names.some(isInside)) length--;
  return first.slice(0, length);
}

/** What the film may be called. Empty when neither the folder nor the files tell. */
export function filmNameFrom(paths: string[]): string {
  if (paths.length === 0) return "";
  const folders = new Set(paths.map((path) => path.slice(0, -fileName(path).length).replace(/[\\/]+$/, "")));
  const folder = folders.size === 1 ? readable(fileName([...folders][0])) : "";
  if (!ANY_FOLDER.test(folder)) return folder;
  const beforeEpisode = (name: string) => {
    const starts = MARKED.map((pattern) => name.search(pattern)).filter((at) => at >= 0);
    return name.slice(0, Math.min(name.length, ...starts));
  };
  const names = paths.map((path) => readable(beforeEpisode(withoutFileFacts(baseName(path)))));
  const name = commonStart(names).replace(/[\s(-]+$/, "");
  return ANY_FOLDER.test(name) ? "" : name;
}
