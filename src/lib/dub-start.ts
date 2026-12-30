/** Pure prefill, episode lookup, and subtitle-source mapping for creating a new dubbing. */
import type { AskedWords, DubbingLanguage, DubbingSummary, SoundLanguage, SubtitleSource } from "./dubbing-api.ts";

export type { AskedWords, DubbingLanguage, SoundLanguage, SubtitleSource };

export interface LastStart {
  language: DubbingLanguage;
  words: AskedWords;
}

export interface Prefill {
  language: DubbingLanguage | null;
  languageFrom: "film" | "last" | null;
  words: AskedWords | null;
  wordsFrom: "episode" | "last" | null;
  problem: { kind: "otherLanguage"; found: SoundLanguage[] } | { kind: "mixed" } | null;
}

const IN_VIDEO_SOURCE: SubtitleSource = { path: null, vietnamese: false, inVideo: true };

/** Maps the user's chosen words source to the `SubtitleSource` sent to Rust. */
export function sourceFor(words: AskedWords, path: string | null): SubtitleSource | null {
  switch (words) {
    case "listen":
      return null;
    case "video":
      return IN_VIDEO_SOURCE;
    case "sourceFile":
      return { path, vietnamese: false };
    case "vietnameseFile":
      return { path, vietnamese: true };
  }
}

/** Type guard for persisted `AskedWords` values loaded from settings. */
export function isAskedWords(value: unknown): value is AskedWords {
  return value === "listen" || value === "video" || value === "sourceFile" || value === "vietnameseFile";
}

/**
 * Returns `askedWords` of the most recently created episode in a film, or null if none is known.
 * Uses `created` (creation timestamp), not list order (which reflects last modification).
 */
export function latestEpisodeWords(
  episodes: readonly Pick<DubbingSummary, "film" | "created" | "askedWords">[],
  filmId: string,
): AskedWords | null {
  let latest: Pick<DubbingSummary, "created" | "askedWords"> | null = null;
  for (const episode of episodes) {
    if (episode.film?.id !== filmId) continue;
    if (latest === null || episode.created > latest.created) {
      latest = episode;
    }
  }
  return latest?.askedWords ?? null;
}

function unique<T>(items: readonly T[]): T[] {
  const seen = new Set<T>();
  const out: T[] = [];
  for (const item of items) {
    if (!seen.has(item)) {
      seen.add(item);
      out.push(item);
    }
  }
  return out;
}

/**
 * Computes prefilled language and words source for the setup screen.
 * Priority: film settings -> remembered last start -> empty.
 */
export function prefill(input: {
  film: { language: DubbingLanguage; words: AskedWords | null } | null;
  last: LastStart | null;
  /** Null while labels are still being read. Null element: that file could not be read. */
  labels: (SoundLanguage[] | null)[] | null;
}): Prefill {
  const { film, last, labels } = input;

  // Inside a film, always take the film's language regardless of track labels.
  if (film !== null) {
    const words = film.words ?? last?.words ?? null;
    const wordsFrom = film.words !== null ? "episode" : last !== null ? "last" : null;
    return {
      language: film.language,
      languageFrom: "film",
      words,
      wordsFrom,
      problem: null,
    };
  }

  // Extract meaningful (non-unmarked) labels from readable videos; unreadable videos are ignored.
  const marked: SoundLanguage[][] =
    labels === null
      ? []
      : labels
          .filter((tracks): tracks is SoundLanguage[] => tracks !== null)
          .map((tracks) => unique(tracks.filter((label) => label !== "unmarked")))
          .filter((tracks) => tracks.length > 0);

  const common =
    marked.length === 0 ? [] : marked[0].filter((label) => marked.every((tracks) => tracks.includes(label)));
  const isMixed = marked.length > 1 && common.length === 0;

  // No film and no remembered start -> leave both empty.
  if (last === null) {
    return {
      language: null,
      languageFrom: null,
      words: null,
      wordsFrom: null,
      problem: isMixed ? { kind: "mixed" } : null,
    };
  }

  // While track labels are still loading, keep language empty so the user is not prefilled with a mismatch,
  // while still prefilling the words source from the last start.
  if (labels === null) {
    return {
      language: null,
      languageFrom: null,
      words: last.words,
      wordsFrom: "last",
      problem: null,
    };
  }

  // Every readable video with meaningful labels must include the remembered language.
  const matchesLast = marked.every((tracks) => tracks.includes(last.language));
  if (matchesLast) {
    return {
      language: last.language,
      languageFrom: "last",
      words: last.words,
      wordsFrom: "last",
      problem: null,
    };
  }

  // Mismatch -> leave only language empty; words source is still prefilled.
  return {
    language: null,
    languageFrom: null,
    words: last.words,
    wordsFrom: "last",
    problem: isMixed ? { kind: "mixed" } : { kind: "otherLanguage", found: common },
  };
}

const LOWER_LANGUAGE_NAMES: Record<DubbingLanguage, string> = {
  english: "tiếng Anh",
  chinese: "tiếng Trung",
  japanese: "tiếng Nhật",
};

/** Pill badge label shown on the language selector when prefilled. */
export function languageNoteFor(from: Prefill["languageFrom"]): string | undefined {
  if (from === "film") return "Theo phim";
  if (from === "last") return "Như lần trước";
  return undefined;
}

/** Pill badge label shown on the words-source selector when prefilled. */
export function wordsNoteFor(from: Prefill["wordsFrom"]): string | undefined {
  if (from === "episode") return "Như tập gần nhất";
  if (from === "last") return "Như lần trước";
  return undefined;
}

/** Warning shown when video track language tags disagree with the remembered language or with each other. */
export function prefillProblemMessage(
  problem: Prefill["problem"],
  lastLanguage: DubbingLanguage | null,
  many: boolean,
  allMarked = true,
): string | null {
  if (problem === null) return null;
  if (problem.kind === "mixed") {
    return "Các video có nhãn ngôn ngữ khác nhau — cả lô dùng chung một tiếng gốc, hãy chọn.";
  }
  const lead = !many ? "Video có nhãn" : allMarked ? "Các video có nhãn" : "Có video mang nhãn";
  const remembered = lastLanguage ? LOWER_LANGUAGE_NAMES[lastLanguage] : null;
  const known = problem.found.filter((label): label is DubbingLanguage => label !== "other" && label !== "unmarked");
  if (known.length > 0) {
    const foundNames = known.map((label) => LOWER_LANGUAGE_NAMES[label]).join(", ");
    return remembered
      ? `${lead} ${foundNames}, khác ${remembered} của lần trước. Hãy chọn lại tiếng gốc.`
      : `${lead} ${foundNames}. Hãy chọn tiếng gốc.`;
  }
  return remembered
    ? `${lead} ngôn ngữ khác ${remembered} của lần trước. Hãy chọn lại tiếng gốc.`
    : `${lead} ngôn ngữ khác. Hãy chọn tiếng gốc.`;
}

/** True when every video in the batch has at least one meaningful (non-unmarked) audio track label. */
export function areAllVideosMarked(labels: (SoundLanguage[] | null)[] | null): boolean {
  return (
    labels !== null &&
    labels.length > 0 &&
    labels.every((tracks) => tracks !== null && tracks.some((label) => label !== "unmarked"))
  );
}

/** Status line for batch subtitle discovery when multiple videos use a subtitle file source. */
export function batchSubtitlesSummary(foundCount: number, totalCount: number, vietnamese: boolean): string {
  if (foundCount <= 0) {
    return vietnamese
      ? "Chưa có tệp tiếng Việt phù hợp cạnh video nào. Hãy chọn nguồn lấy lời khác."
      : "Chưa có tệp tiếng gốc phù hợp cạnh video nào. Hãy chọn nguồn lấy lời khác.";
  }
  const missing = totalCount - foundCount;
  if (missing <= 0) {
    return `Cả ${totalCount} video đều có tệp phụ đề cùng tên.`;
  }
  return `${foundCount}/${totalCount} video có tệp cùng tên, ${missing} video sẽ được nghe.`;
}

/** Tracks whether a single-video subtitle file was chosen/dropped by the user or auto-found by the app. */
export interface SubtitleFileChoice {
  path: string;
  /** Null when picked manually or dropped by the user; records the lookup key when auto-found beside the video. */
  autoFor: { words: "sourceFile" | "vietnameseFile"; language: DubbingLanguage | null } | null;
}

/** Lookup key recorded alongside an auto-found subtitle file (`vietnameseFile` does not depend on source language). */
export function autoFoundFor(
  words: "sourceFile" | "vietnameseFile",
  language: DubbingLanguage | null,
): NonNullable<SubtitleFileChoice["autoFor"]> {
  return { words, language: words === "sourceFile" ? language : null };
}

/**
 * Returns the active subtitle file path for the current `words` and `language`.
 * User-given files (picked manually or dropped) stay active; auto-found files are discarded if their words source
 * or (for source subtitles) source language no longer matches so the app searches again cleanly.
 */
export function effectiveSubtitleFile(
  choice: SubtitleFileChoice | null,
  words: AskedWords | null,
  language: DubbingLanguage | null,
): string | null {
  if (choice === null) return null;
  if (choice.autoFor === null) return choice.path;
  if (choice.autoFor.words !== words) return null;
  if (choice.autoFor.words === "sourceFile" && choice.autoFor.language !== language) return null;
  return choice.path;
}

/** Keeps a single-video subtitle choice only when the selection still holds that exact single video. */
export function fileAfterVideosChange<T>(
  prevVideos: readonly string[],
  nextVideos: readonly string[],
  currentFile: T | null,
): T | null {
  if (prevVideos.length === 1 && nextVideos.length === 1 && prevVideos[0] === nextVideos[0]) {
    return currentFile;
  }
  return null;
}

export interface SetupSelections<FileChoice = SubtitleFileChoice> {
  chosenLanguage: DubbingLanguage | null;
  chosenWords: AskedWords | null;
  file: FileChoice | null;
}

/** Attaching to an existing film clears only the manual language override so the film's language applies while keeping chosen words and file. */
export function joinFilmSelections<FileChoice = SubtitleFileChoice>(
  state: SetupSelections<FileChoice>,
  prevVideos: readonly string[],
  nextVideos: readonly string[],
): SetupSelections<FileChoice> {
  return {
    chosenLanguage: null,
    chosenWords: state.chosenWords,
    file: fileAfterVideosChange(prevVideos, nextVideos, state.file),
  };
}

/** True when `SubtitleFileButton` needs to search beside the video for a matching subtitle file. */
export function shouldLookupBeside(path: string | null): boolean {
  return path === null;
}

/** Builds the `SubtitleSource` payload sent on start; multi-video batches never carry a single-video file path. */
export function subtitleSourceForStart(words: AskedWords, file: string | null, many: boolean): SubtitleSource | null {
  return sourceFor(words, many ? null : file);
}

/** Derives effective setup choices without letting late track labels overwrite explicit user picks. */
export function resolveSetupState(input: {
  chosenLanguage: DubbingLanguage | null;
  chosenWords: AskedWords | null;
  film: { language: DubbingLanguage; words: AskedWords | null } | null;
  last: LastStart | null;
  labels: (SoundLanguage[] | null)[] | null;
  many: boolean;
}) {
  const { chosenLanguage, chosenWords, film, last, labels, many } = input;
  const filled = prefill({ film, last, labels });
  const language = chosenLanguage ?? filled.language;
  const words = chosenWords ?? filled.words;
  const languageNote = chosenLanguage === null ? languageNoteFor(filled.languageFrom) : undefined;
  const wordsNote = chosenWords === null ? wordsNoteFor(filled.wordsFrom) : undefined;
  const languageWarning =
    chosenLanguage === null
      ? prefillProblemMessage(filled.problem, last?.language ?? null, many, areAllVideosMarked(labels))
      : null;
  const waitingForLabels = film === null && last !== null && chosenLanguage === null && labels === null;
  return { filled, language, words, languageNote, wordsNote, languageWarning, waitingForLabels };
}

export type StartBlockReason =
  | "notReady"
  | "waitingForLabels"
  | "noLanguage"
  | "noWords"
  | "blocked"
  | "lacksModels"
  | "lacksReader"
  | "lacksFile"
  | "lacksBatchFiles"
  | "noVoice"
  | "creating";

/** First reason the start button must stay disabled, or null when ready to start. */
export function startBlockReason(input: {
  ready: boolean;
  waitingForLabels: boolean;
  language: DubbingLanguage | null;
  words: AskedWords | null;
  blocked: string | null;
  lacksModels: boolean;
  lacksReader: boolean;
  many: boolean;
  file: string | null;
  batchFoundCount: number | null;
  readAloud: boolean;
  voice: string;
  creating: boolean;
}): StartBlockReason | null {
  if (input.creating) return "creating";
  if (!input.ready) return "notReady";
  if (input.waitingForLabels) return "waitingForLabels";
  if (!input.language) return "noLanguage";
  if (!input.words) return "noWords";
  if (input.blocked !== null) return "blocked";
  if (input.lacksModels) return "lacksModels";
  if (input.lacksReader) return "lacksReader";
  const isFile = input.words === "sourceFile" || input.words === "vietnameseFile";
  if (!input.many && isFile && input.file === null) return "lacksFile";
  if (input.many && isFile && (input.batchFoundCount === null || input.batchFoundCount === 0)) return "lacksBatchFiles";
  if (input.readAloud && !input.voice) return "noVoice";
  return null;
}

/** Runs either queue addition or single creation and remembers start choices strictly after at least one project is created. */
export async function runDubStart(input: {
  lineUp: boolean;
  queueAdd: () => Promise<string[]>;
  createSingle: (onCreated: () => void) => Promise<void>;
  onRemember: () => void;
  onQueueDone: (added: string[]) => Promise<void> | void;
  onSingleDone: () => void;
}): Promise<boolean> {
  if (input.lineUp) {
    const added = await input.queueAdd();
    if (added.length === 0) return false;
    input.onRemember();
    await input.onQueueDone(added);
    return true;
  }
  let created = false;
  await input.createSingle(() => {
    created = true;
    input.onRemember();
    input.onSingleDone();
  });
  return created;
}
