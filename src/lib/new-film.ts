/** What videos are called that are being prepared: on their own, or as episodes of a film. */
import type { NewVideo } from "./dub-queue-api.ts";
import type { DubbingSummary, VideoAdds } from "./dubbing-api.ts";
import { episodesOf, filmNameFrom } from "./episode-numbers.ts";
import { baseName, fileName } from "./format.ts";
import { clashes, compareEpisodes, episodeFrom, safeFileName } from "./video-names.ts";

export interface Naming {
  /** Several videos are one film, unless the user says otherwise. */
  asFilm: boolean;
  /** Id of a film the user has, which gets more episodes. */
  known: string | null;
  /** What the film is called, as it was typed. */
  film: string;
  /** The user wrote it, so other videos do not change it. */
  filmTyped: boolean;
  /** By path, as they were typed. */
  episodes: Record<string, string>;
  names: Record<string, string>;
}

export const NO_NAMES: Naming = { asFilm: true, known: null, film: "", filmTyped: false, episodes: {}, names: {} };

export const isFilm = (paths: string[], naming: Naming) => naming.known !== null || (paths.length > 1 && naming.asFilm);

/** Reads what is not known yet from the names of these files. */
export function withVideos(naming: Naming, paths: string[]): Naming {
  const found = episodesOf(paths);
  const episodes = Object.fromEntries(paths.map((path, i) => [path, naming.episodes[path]?.trim() ? naming.episodes[path] : (found[i] ?? "")]));
  return { ...naming, episodes: { ...naming.episodes, ...episodes }, film: naming.filmTyped ? naming.film : filmNameFrom(paths) };
}

const byName = new Intl.Collator("vi", { numeric: true, sensitivity: "base" });

/** By their numbers. Those without one come last. */
export function sorted(paths: string[], naming: Naming): string[] {
  const numbers = new Map(paths.map((path) => [path, episodeFrom(naming.episodes[path] ?? "")]));
  return [...paths].sort((a, b) => {
    const [first, second] = [numbers.get(a) ?? null, numbers.get(b) ?? null];
    if (first !== null && second !== null) return compareEpisodes(first, second);
    if (first !== null || second !== null) return first !== null ? -1 : 1;
    return byName.compare(fileName(a), fileName(b));
  });
}

/** Why videos cannot be added yet, by path. `taken` are the episodes the film has already. */
export function problemsOf(paths: string[], naming: Naming, taken: string[]): Map<string, string> {
  const problems = new Map<string, string>();
  if (!isFilm(paths, naming)) {
    for (const path of paths) if (naming.names[path]?.trim() && safeFileName(naming.names[path]) === null) problems.set(path, "Tên này không dùng làm tên tệp được");
    return problems;
  }
  const numbers = paths.map((path) => episodeFrom(naming.episodes[path] ?? ""));
  paths.forEach((path, i) => {
    const number = numbers[i];
    if (number === null) {
      problems.set(path, naming.episodes[path]?.trim() ? "Số tập là số như 7, hoặc 7-8 khi một tệp có hai tập" : "Chưa rõ tập mấy, hãy điền số");
      return;
    }
    const has = taken.find((other) => clashes(other, number));
    if (has !== undefined) problems.set(path, `Phim đã có tập ${has}`);
    else if (numbers.some((other, j) => i !== j && other !== null && clashes(other, number))) problems.set(path, "Trùng số với tập khác");
  });
  return problems;
}

/** What has to be done before the videos can be added, or null. */
export function stopReason(paths: string[], naming: Naming, taken: string[]): string | null {
  if (isFilm(paths, naming) && naming.known === null) {
    if (!naming.film.trim()) return "Đặt tên cho phim trước đã.";
    if (safeFileName(naming.film) === null) return "Tên phim này không dùng làm tên tệp được. Hãy đặt tên có chữ hoặc số.";
  }
  const { size } = problemsOf(paths, naming, taken);
  if (size === 0) return null;
  if (!isFilm(paths, naming)) return "Có tên không dùng làm tên tệp được. Hãy sửa lại.";
  return `Còn ${size} video chưa có số tập đúng. Điền số, hoặc bỏ video đó.`;
}

/** Numbers between the first and the last one that no video has. */
export function missingEpisodes(episodes: string[]): number[] {
  const whole = episodes.filter((episode) => !episode.includes(".")).map((episode) => episode.split("-").map(Number));
  const has = (number: number) => whole.some(([first, last = first]) => first <= number && number <= last);
  const numbers = whole.flat();
  const missing = [];
  for (let number = Math.min(...numbers) + 1; number < Math.max(...numbers); number++) if (!has(number)) missing.push(number);
  return missing;
}

export function newVideos(paths: string[], naming: Naming): NewVideo[] {
  const areEpisodes = isFilm(paths, naming);
  return paths.map((path) => ({
    path,
    name: areEpisodes ? null : naming.names[path]?.trim() || null,
    episode: areEpisodes ? episodeFrom(naming.episodes[path] ?? "") : null,
  }));
}

/** The same as `Adds::label` in `src-tauri/src/dubbing/project.rs`. */
const LABELS: Record<VideoAdds, string> = { both: "tiếng Việt", subtitles: "vietsub", voice: "lồng tiếng" };
const ENDINGS: Record<string, string> = { m4v: "mp4", webm: "mkv" };

/** What the finished file will be called. A number is only added when that name is taken. Null for a name no file can have. */
export function finishedName(title: string | null, video: string, adds: VideoAdds): string | null {
  const stem = title === null ? baseName(video) : safeFileName(title);
  const ending = video.split(".").pop()?.toLowerCase() ?? "";
  return stem && `${stem} (${LABELS[adds]}).${ENDINGS[ending] ?? ending}`;
}

/** The folder new videos of a film go into. */
export const filmFolderName = (film: string) => finishedName(film, "", "both")?.replace(/\.$/, "") ?? null;

const folderOf = (path: string) => path.slice(0, -fileName(path).length).toLowerCase();
const key = (name: string) => name.normalize("NFC").trim().replace(/\s+/g, " ").toLowerCase();

/** The film of the user that these videos seem to belong to: it has others from the same folder, or the same name. */
export function knownFilmFor<F extends { id: string; name: string }>(paths: string[], name: string, films: F[], list: Pick<DubbingSummary, "video" | "film">[]): F | null {
  const [folder, ...others] = new Set(paths.map(folderOf));
  const beside = others.length > 0 || folder === undefined ? undefined : list.find((item) => item.film && folderOf(item.video) === folder)?.film?.id;
  return films.find((film) => film.id === beside) ?? films.find((film) => key(name) !== "" && key(film.name) === key(name)) ?? null;
}
