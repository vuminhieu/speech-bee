/** Typed wrappers around the Rust commands in `src-tauri/src/dubbing/queue_commands.rs`. */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { DubbingLanguage, DubbingSettings, DubbingStep, EpisodeOf, SubtitleSource } from "@/lib/dubbing-api";

export interface QueueItem {
  id: string;
  title: string;
  film: EpisodeOf | null;
  language: DubbingLanguage;
  nextStep: DubbingStep | null;
  waitsForReview: boolean;
  /** Waits until the user approved another one, whose names it may need. */
  held: boolean;
  /** Its video was written. It may have been changed since. */
  exported: boolean;
  /** Places of that video where something may be wrong. */
  placesToWatch: number;
  seconds: number | null;
  /** Path of a frame of the video. */
  picture: string | null;
  /** Why it was left out. */
  leftOut: string | null;
}

export interface DubQueue {
  items: QueueItem[];
  /** It goes on by itself as long as there is something to do. */
  active: boolean;
  /** Why it stopped by itself. */
  stopped: string | null;
  /** Id of the one that is worked on. */
  current: string | null;
}

export interface QueueProgress {
  id: string;
  /** Null while it is only read ahead. */
  step: DubbingStep | null;
  /** Of the whole video, or of its lines when it is read ahead. */
  share: number;
}

export interface NewVideo {
  path: string;
  /** Null for the one of the file. Means nothing for an episode. */
  name: string | null;
  /** See `episodeFrom`. Needed in a film. */
  episode: string | null;
}

/** The name of a new film, or the id of one that is there. */
export type ForFilm = { new: string } | { known: string };

export interface AddedToQueue {
  ids: string[];
  refused: { video: string; reason: string }[];
  lacksSpace: string | null;
}

export const dubbingQueue = () => invoke<DubQueue>("dubbing_queue");
/** Each video is looked at first, so this takes a second or two for each. */
export const addToDubbingQueue = (videos: NewVideo[], film: ForFilm | null, language: DubbingLanguage, settings: DubbingSettings, stopForReview: boolean, afterFirst: boolean, subtitles: SubtitleSource | null) =>
  invoke<AddedToQueue>("add_to_dubbing_queue", { videos, film, language, settings, stopForReview, afterFirst, subtitles });
export const startDubbingQueue = () => invoke<void>("start_dubbing_queue");
export const pauseDubbingQueue = () => invoke<void>("pause_dubbing_queue");
export const orderDubbingQueue = (ids: string[]) => invoke<void>("order_dubbing_queue", { ids });
/** The dubbing itself stays. */
export const removeFromDubbingQueue = (id: string) => invoke<void>("remove_from_dubbing_queue", { id });
export const retryInDubbingQueue = (id: string) => invoke<void>("retry_in_dubbing_queue", { id });
/** The videos among these files and right inside these folders. `skipped`: others that cannot be used, and folders with videos inside a folder. */
export const videosIn = (paths: string[]) => invoke<{ videos: string[]; skipped: string[] }>("videos_in", { paths });
/** Who could use the names of a dubbing: `videos` that are not approved, and episodes its film gets `later`. */
export interface WithoutNames {
  videos: number;
  later: boolean;
}
export const countWithoutNames = (id: string) => invoke<WithoutNames>("count_without_names", { id });
/** One that is being worked on gets them when its step is over. */
export const shareNames = (id: string) => invoke<void>("share_names", { id });

export const onDubbingQueue = (told: (queue: DubQueue) => void) => listen<DubQueue>("dubbing-queue", ({ payload }) => told(payload));
export const onQueueProgress = (told: (progress: QueueProgress) => void) => listen<QueueProgress>("dubbing-queue-progress", ({ payload }) => told(payload));
