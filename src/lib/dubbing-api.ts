/** Typed wrappers around the Rust commands in `src-tauri/src/dubbing/commands.rs`. */
import { Channel, convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Clip } from "@/lib/api";
import type { Area, SubtitleLook } from "@/lib/dub-look";
import type { Redo } from "@/lib/dub-redo";

/** What is spoken in the video. */
export type DubbingLanguage = "english" | "chinese" | "japanese";
export const LANGUAGE_NAMES: Record<DubbingLanguage, string> = { english: "Tiếng Anh", chinese: "Tiếng Trung", japanese: "Tiếng Nhật" };
/** For the `lang` of original words: Chinese and Japanese write some of the same characters differently. */
export const LANGUAGE_CODES: Record<DubbingLanguage, string> = { english: "en", chinese: "zh", japanese: "ja" };
/** In the order they are offered. */
export const LANGUAGES = (["english", "chinese", "japanese"] as const).map((id) => ({ id, name: LANGUAGE_NAMES[id] }));
/** Within a sentence. */
export const languageName = (language: DubbingLanguage) => LANGUAGE_NAMES[language].replace("Tiếng", "tiếng");
export type DubbingKind = "film" | "talk";
/** How well the original voice is heard under the new one. The levels are in `src-tauri/src/dubbing/project.rs`. */
export type OriginalVoice = "clear" | "quiet" | "faint" | "removed";
/** What the video gets. */
/** How a line is read. The same as `Emotion` in `src-tauri/src/dubbing/project.rs`. */
export type Emotion = "usual" | "happy" | "sad" | "angry";
export type VideoAdds = "both" | "subtitles" | "voice";
export type DubbingStep = "listen" | "translate" | "read" | "removeVoice" | "mix" | "write";
export type SoundLanguage = DubbingLanguage | "other" | "unmarked";
export type AskedWords = "listen" | "video" | "sourceFile" | "vietnameseFile";

/** A timed subtitle cue prepared by Rust; `text` uses "\n" between rows. */
export interface Cue {
  start: number;
  end: number;
  text: string;
}

export interface VideoName {
  /** How it is really written. For a Chinese or Japanese video: how it is written in Vietnamese. */
  name: string;
  /** What the recogniser makes of it, separated by commas. For a Chinese or Japanese video: how it is written there. */
  heard: string;
}

export interface DubbingSettings {
  kind: DubbingKind;
  /** Tells the translator who is who and how names are written. */
  notes: string;
  names: VideoName[];
  voice: string;
  originalVoice: OriginalVoice;
  adds: VideoAdds;
  /** Draws the subtitles into the picture. Means nothing without subtitles. */
  burnSubtitles: boolean;
  /** How they look there. */
  look: SubtitleLook;
}

/** Subtitles the user has. Without a path the one beside the video is used, if there is one. */
export interface SubtitleSource {
  path: string | null;
  /** Otherwise in the language of the video. */
  vietnamese: boolean;
  /** No file: those that the video itself has, in its own language. */
  inVideo?: boolean;
}

/** The subtitles that are in the video. */
export const IN_VIDEO: SubtitleSource = { path: null, vietnamese: false, inVideo: true };

/** What can be installed at once. The same as `ToolSet` in `src-tauri/src/dubbing/tools.rs`. */
export type ToolSet = DubbingLanguage | "screenText";

export interface DubLine {
  /** Seconds from the start of the video. */
  start: number;
  end: number;
  /** What is said, in the language of the video. Empty when the user brought Vietnamese subtitles. */
  en: string;
  /** The full translation. */
  vi: string;
  /** A word in `vi` that is no Vietnamese. It means nothing once the word is gone. */
  oddWord: string | null;
  /** What the recogniser made of it, when a subtitle in the picture corrected `en`. */
  heard: string | null;
  /** What a subtitle in the picture says, when it is something else than `en`. Gone once the translation is approved. */
  onScreen: string | null;
  /** What is really read, when it was worded shorter to fit; null until it is read. */
  spoken: string | null;
  edited: boolean;
  /** Keeps the original sound. */
  skip: boolean;
  /** Nobody speaks there, only a cough or a cry was heard. Left out on purpose. */
  onlySounds?: boolean;
  /** Id of the voice that reads it. Null for the one of the video. */
  voice: string | null;
  emotion: Emotion;
  /** When it is read, and how much faster than normal. */
  placed: { at: number; until: number; speed: number } | null;
}

/** Which part of a film a dubbing is. Its title is made from it. */
export interface EpisodeOf {
  /** Of the film. */
  id: string;
  name: string;
  /** See `episodeFrom`. */
  episode: string;
}

/** The same as `Problem` in `src-tauri/src/dubbing/compare.rs`. */
export interface VideoProblem {
  /** `unreadable`: the file cannot be opened at all. `shorter`: the picture ends too early. `lineMissing`: the voice is not heard where it should read a line. */
  fault: "unreadable" | "shorter" | "otherPicture" | "otherSound" | "lineMissing";
  /** Seconds. Both are the same when only a moment was looked at. */
  from: number;
  until: number;
}

export interface PendingExport {
  adds: VideoAdds;
  burnSubtitles: boolean;
  recovered: boolean;
}

export interface Dubbing extends DubbingSettings {
  id: string;
  language: DubbingLanguage;
  /** `notInVideo`: the user wanted the subtitles of the video, but it has none, so they were listened for. */
  wordsFrom: "listening" | "video" | "notInVideo";
  video: string;
  /** Given by the user. */
  name: string | null;
  film: EpisodeOf | null;
  /** `name`, or what the video is called. */
  title: string;
  output: string | null;
  /** The video everything was made from. */
  source: { seconds: number } | null;
  /** Also steps that the chosen result does not need. */
  finished: DubbingStep[];
  /** The large working files were removed to free space. */
  trimmed: boolean;
  /** The video was written, and nothing was changed since. */
  exported: boolean;
  lines: DubLine[];
  /** Those the user deleted, which can be brought back. */
  removed: DubLine[];
  /** The user approved the translation, or never wanted to be asked. Nothing is read before. */
  approved: boolean;
  /** The translation is finished but not approved. The original lines can be corrected only now. */
  waitsForReview: boolean;
  /** Null once the video is written and nothing changed since. A trimmed dubbing can be exported and still have steps left. */
  nextStep: DubbingStep | null;
  videoFound: boolean;
  /** The finished sound. It is older than the lines while `nextStep` is not `write` or null. */
  sound: { path: string; version: number } | null;
  /** Path of a frame of the video. */
  picture: string | null;
  /** Size of the exported video at `output`. Null before the export and when the file is gone. */
  outputBytes: number | null;
  /** The newest finished video that is still there. `output` may already name the next one. */
  lastVideo: string | null;
  /** Every video that was written, also those that are gone. */
  exports: { path: string; /** Where it may be wrong. Null when nobody looked. */ problems: VideoProblem[] | null; /** What should be covered only at times is covered all the time: no subtitles were found there. */ alwaysCovered: boolean }[];
  /** Some lines were read before the user changed how their words are read. */
  outdatedWords: boolean;
  /** The kind of video, names or notes were changed since, and the translator was not told. */
  translationIsOld: boolean;
  /** Present after startup cleaned up an export interrupted by an abrupt exit. */
  pendingExport: PendingExport | null;
  /** Subtitle cues for the preview player, matching the exported splitting rules. */
  cues: Cue[];
}

/** What is known of a video before it is dubbed. */
export interface VideoLook {
  seconds: number;
  bytes: number;
  picture: string | null;
  /** Colours for bright screens. They become the usual ones when subtitles are drawn into the picture. */
  isHdr: boolean;
}

export interface DubbingSummary {
  id: string;
  video: string;
  title: string;
  film: EpisodeOf | null;
  /** When the project was created, in milliseconds since Unix epoch. */
  created: number;
  /** How the user originally asked to source the words, if recorded or inferred. */
  askedWords: AskedWords | null;
  nextStep: DubbingStep | null;
  waitsForReview: boolean;
  exported: boolean;
  /** Places of its video where something may be wrong. */
  placesToWatch: number;
  trimmed: boolean;
  /** Everything the app keeps for it, without the finished videos. */
  bytes: number;
  /** What trimming gives back; 0 when it is not possible. */
  freeable: number;
  lines: number;
  translated: number;
  /** Null before the work starts. */
  seconds: number | null;
  picture: string | null;
  /** Why it cannot be opened. */
  problem: string | null;
}

/** A video the app wrote that is still there. */
export interface FinishedVideo {
  path: string;
  bytes: number;
  /** Goes together with the video. */
  subtitles: string | null;
  /** Why it cannot be deleted from here. */
  keptBecause: string | null;
}

export interface FinishedVideos {
  videos: FinishedVideo[];
  /** The app cannot tell whether it wrote this one. */
  unknown: string | null;
}

export interface DeletedVideos {
  /** False when a video was refused. What it belongs to then stays. */
  deleted: boolean;
  trashed: string[];
  kept: { path: string; reason: string }[];
}

export interface DubbingProgress {
  step: DubbingStep;
  /** Finished fraction of this step, 0 to 1. */
  stepShare: number;
  /** Lines that were just translated, the last one first. */
  latest: { en: string; vi: string }[];
  /** Finished fraction of everything being done, 0 to 1. */
  share: number;
}

export interface LineChange {
  index: number;
  vi?: string;
  skip?: boolean;
  /** Only while the translation waits for review. The line is translated again, unless the user wrote or skipped it. */
  en?: string;
  /** Id of the voice that reads it. Empty for the one of the video. */
  voice?: string;
  emotion?: Emotion;
}

export interface LineText {
  vi: string;
  spoken: string | null;
  edited: boolean;
}

export interface TextSwap {
  index: number;
  start: number;
  end: number;
  expected: LineText;
  next: LineText;
}

export interface Swapped {
  dubbing: Dubbing;
  skipped: number[];
}

export interface FileMark {
  bytes: number;
  modified: { secs_since_epoch: number; nanos_since_epoch: number };
}

export interface NamedPlace {
  folder: string;
  stem: string;
}

export type ExportPlace =
  | { kind: "new"; at: NamedPlace | null }
  | { kind: "replace"; path: string; seen: FileMark };

export interface ExportChoice {
  adds: VideoAdds;
  burnSubtitles: boolean;
  place: ExportPlace;
}

export type RefusalCode =
  | "gone"
  | "changedOutside"
  | "inUse"
  | "readOnly"
  | "otherKind"
  | "originalVideo"
  | "nothingChanged"
  | "notOurs"
  | "unsure"
  | "otherContainer"
  | "folderGone"
  | "badName"
  | "noSpace";

export interface Refusal {
  code: RefusalCode;
  message: string;
}

export interface ReplacePlan {
  path: string;
  seen: FileMark | null;
  refusal: Refusal | null;
}

export interface ExportPlan {
  newPlace: string;
  nameTaken: boolean;
  replace: ReplacePlan | null;
  refusal: Refusal | null;
  linesToRead: number;
  linesReadAloud: number;
  outdatedWords: boolean;
  neededBytes: number;
  freeBytes: number | null;
}

export interface Exported {
  dubbing: Dubbing;
  replaced: boolean;
  afterStop: boolean;
  /** True when stopped before placement; `oldIntact` then reflects a live FileMark check in Rust. */
  stopped?: boolean;
  oldIntact?: boolean;
  warning?: string | null;
}

/** The same as `LineEdit` in `src-tauri/src/dubbing/line_edit.rs`. */
export type LineEdit =
  | { kind: "split"; index: number; at: number }
  | { kind: "join"; index: number }
  | { kind: "times"; index: number; start: number; end: number }
  | { kind: "remove"; indices: number[] }
  /** These count in `Dubbing.removed`. */
  | { kind: "restore"; indices: number[] };

type OnProgress = (progress: DubbingProgress) => void;

function progressChannel(onProgress: OnProgress) {
  const channel = new Channel<DubbingProgress>();
  channel.onmessage = onProgress;
  return channel;
}

/** The next run reads the lines again whose words are read differently now. */
export const readDubbingAgain = (id: string) => invoke<Dubbing>("read_dubbing_again", { id });

export const fileUrl = (path: string) => convertFileSrc(path);
export const soundUrl = ({ path, version }: { path: string; version: number }) => `${convertFileSrc(path)}?v=${version}`;

/** The tools and models dubbing needs, which the user installs from inside the app. */
export interface DubbingTools {
  /** Names of what is not installed yet. */
  missing: string[];
  /** Size of what is missing, and how much of that was downloaded before. */
  totalBytes: number;
  doneBytes: number;
  /** Why dubbing may not work well on this computer. */
  shortcoming: string | null;
  /** True when the best GPU has less than 11 GiB VRAM, so translation takes longer. */
  translatesSlowly: boolean;
}

export type ToolsProgress = Pick<DubbingTools, "totalBytes" | "doneBytes">;

/** Rust commands in `src-tauri/src/dubbing/tools.rs`. English is what every dubbing needs, Chinese what comes on top of it. */
export const dubbingTools = (set: ToolSet) => invoke<DubbingTools>("dubbing_tools", { set });
export const cancelDubbingTools = () => invoke<void>("cancel_dubbing_tools");

/** Resolves to false when it was stopped. The next call goes on from there. */
export function installDubbingTools(set: ToolSet, onProgress: (progress: ToolsProgress) => void) {
  const channel = new Channel<ToolsProgress>();
  channel.onmessage = onProgress;
  return invoke<boolean>("install_dubbing_tools", { set, onProgress: channel });
}
export const listDubbings = () => invoke<DubbingSummary[]>("list_dubbings");
/** Fails when the video cannot be dubbed, and says why. */
export const lookAtVideo = (video: string) => invoke<VideoLook>("look_at_video", { video });
/** With `stopForReview` the work stops after the translation, until it is approved. Without a name it is called like the video. */
export const createDubbing = (video: string, name: string | null, language: DubbingLanguage, settings: DubbingSettings, stopForReview: boolean, subtitles: SubtitleSource | null) =>
  invoke<Dubbing>("create_dubbing", { video, name, language, settings, stopForReview, subtitles });
export const soundLanguages = (videos: string[]) => invoke<(SoundLanguage[] | null)[]>("sound_languages", { videos });
export const subtitlesBeside = (videos: string[], language: DubbingLanguage, vietnamese: boolean) =>
  invoke<(string | null)[]>("subtitles_beside", { videos, language, vietnamese });
/** Fails when nothing in the file can be read. */
export const subtitlesAreVietnamese = (path: string) => invoke<boolean>("subtitles_are_vietnamese", { path });
/** Resolves to the path of a picture: a frame of the video with this subtitle, as the finished video would have it. */
export const drawSubtitleSample = (video: string, look: SubtitleLook, seconds: number, text: string) =>
  invoke<string>("draw_subtitle_sample", { video, look, seconds, text });
/** Where a video has subtitles of its own in its picture. Null when it has none. Ends the search before. */
export const findOriginalSubtitles = (video: string, language: DubbingLanguage) => invoke<Area | null>("find_original_subtitles", { video, language });
export const stopFindingSubtitles = () => invoke<void>("stop_finding_subtitles");
/** Forgets what has to be made anew; running or exporting it does the rest. Fails before anything is lost when the video could not be made. */
export const redoDubbing = (id: string, settings: DubbingSettings, redo: Redo, stopForReview: boolean) =>
  invoke<Dubbing>("redo_dubbing", { id, settings, redo, stopForReview });
export const openDubbing = (id: string) => invoke<Dubbing>("open_dubbing", { id });
export const changeDubbingLines = (id: string, changes: LineChange[]) => invoke<Dubbing>("change_dubbing_lines", { id, changes });
export const swapDubbingTexts = (id: string, swaps: TextSwap[]) => invoke<Swapped>("swap_dubbing_texts", { id, swaps });
/** All lines after it get other numbers. */
export const editDubbingLine = (id: string, edit: LineEdit) => invoke<Dubbing>("edit_dubbing_line", { id, edit });
export const changeDubbingSettings = (id: string, settings: DubbingSettings) => invoke<Dubbing>("change_dubbing_settings", { id, settings });
/** Fails while lines wait for a new translation. */
export const approveDubbing = (id: string) => invoke<Dubbing>("approve_dubbing", { id });
export const moveDubbingVideo = (id: string, video: string) => invoke<Dubbing>("move_dubbing_video", { id, video });
/** Videos that are written from then on have the name too. An empty one brings back the one of the video. */
/** The user finds the newest finished video right. */
export const acceptDubbedVideo = (id: string) => invoke<Dubbing>("accept_dubbed_video", { id });
export const renameDubbing = (id: string, name: string) => invoke<Dubbing>("rename_dubbing", { id, name });
export const deleteDubbing = (id: string) => invoke<void>("delete_dubbing", { id });
export const finishedVideos = (id: string) => invoke<FinishedVideos>("finished_videos", { id });
export const deleteDubbingAndVideos = (id: string) => invoke<DeletedVideos>("delete_dubbing_and_videos", { id });
/** Resolves to the freed bytes. */
export const trimDubbing = (id: string) => invoke<number>("trim_dubbing", { id });
export const cancelDubbing = () => invoke<void>("cancel_dubbing");
export const previewDubbingLine = (text: string, voice: string, emotion: Emotion) => invoke<Clip>("preview_dubbing_line", { text, voice, emotion });
export const showDubbedVideo = (id: string) => invoke<void>("show_dubbed_video", { id });
export const playDubbedVideo = (id: string) => invoke<void>("play_dubbed_video", { id });

/** Makes the sound if there is to be one, and with `write` also the video, next to the original. Stops after the translation when that is not approved. Resolves to null when cancelled. */
export const runDubbing = (id: string, write: boolean, onProgress: OnProgress) =>
  invoke<Dubbing | null>("run_dubbing", { id, write, onProgress: progressChannel(onProgress) });
/** How many lines were read before the approval. */
export interface ReadAhead {
  done: number;
  total: number;
}
/** Reads the translation while it waits for the approval. It stops for everything else, and calling it again starts it anew. Resolves to whether it came to the end. */
export function readDubbingAhead(id: string, onProgress: (progress: ReadAhead) => void) {
  const channel = new Channel<ReadAhead>();
  channel.onmessage = onProgress;
  return invoke<boolean>("read_dubbing_ahead", { id, onProgress: channel });
}
/** Read-only check of where the video will be saved, whether overwriting is safe, lines to read, and disk space. */
export const exportPlan = (id: string, adds: VideoAdds, burnSubtitles: boolean, place: ExportPlace | null) =>
  invoke<ExportPlan>("export_plan", { id, adds, burnSubtitles, place });
/** Exports the video to a new file or safely replaces the last export. Returns `stopped: true` when stopped before placement. */
export const exportDubbing = (id: string, choice: ExportChoice, onProgress: OnProgress) =>
  invoke<Exported>("export_dubbing", { id, choice, onProgress: progressChannel(onProgress) });
/** Clears the recovered interrupted-export notice on a project. */
export const dismissPendingExport = (id: string) => invoke<Dubbing>("dismiss_pending_export", { id });
