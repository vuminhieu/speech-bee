/** What the app keeps for the user. Rust commands in `src-tauri/src/saved/commands.rs`. */
import { invoke } from "@tauri-apps/api/core";
import type { SttModel, Transcript } from "@/lib/api";
import type { DubbingLanguage, VideoName } from "@/lib/dubbing-api";

/** One text read aloud, without the parts that can be long. */
export interface SavedReading {
  id: string;
  /** Milliseconds since 1970. */
  createdAt: number;
  /** Given by the user. */
  name: string | null;
  excerpt: string;
  /** The same for readings of the same text. */
  textHash: string;
  voiceId: string;
  voiceName: string;
  speed: number;
  seconds: number;
  elapsedSeconds: number;
  path: string;
  /** False when the file is gone or was cut off. */
  hasSound: boolean;
}

export interface ReadingDetails {
  text: string;
  peaks: number[];
}

export interface TranscriptEntry {
  id: string;
  createdAt: number;
  /** Given by the user. */
  name: string | null;
  /** The file it came from. */
  path: string;
  audioSeconds: number;
  excerpt: string;
}

export interface SavedTranscript extends Transcript {
  /** Empty when it could not be saved. */
  id: string;
  createdAt: number;
  name: string | null;
  path: string;
  model: SttModel;
  sourceExists: boolean;
}

/** `total` counts all, listed or not. `notice` says what is wrong with the saved data. */
interface Listed {
  total: number;
  notice: string | null;
}

/** Deleted items can be restored until they are purged or the app starts again. */
export interface Deleting {
  delete: (ids: string[]) => Promise<void>;
  restore: (ids: string[]) => Promise<void>;
  /** Resolves to how many are left for the next start, because a file is in use. */
  purge: (ids: string[]) => Promise<number>;
}

export const listReadings = (limit: number) => invoke<Listed & { readings: SavedReading[] }>("list_readings", { limit });
export const openReading = (id: string) => invoke<ReadingDetails>("open_reading", { id });
/** An empty name brings back the usual one. */
export const renameReading = (id: string, name: string) => invoke<void>("rename_reading", { id, name });
export const deletingReadings: Deleting = {
  delete: (ids) => invoke("delete_readings", { ids }),
  restore: (ids) => invoke("restore_readings", { ids }),
  purge: (ids) => invoke("purge_readings", { ids }),
};

export const listTranscripts = (limit: number) =>
  invoke<Listed & { transcripts: TranscriptEntry[] }>("list_transcripts", { limit });
export const openTranscript = (id: string) => invoke<SavedTranscript>("open_transcript", { id });
export const renameTranscript = (id: string, name: string) => invoke<void>("rename_transcript", { id, name });
/** Corrects one line. */
export const changeTranscript = (id: string, index: number, text: string) => invoke<void>("change_transcript", { id, index, text });
export const deletingTranscripts: Deleting = {
  delete: (ids) => invoke("delete_transcripts", { ids }),
  restore: (ids) => invoke("restore_transcripts", { ids }),
  purge: (ids) => invoke("purge_transcripts", { ids }),
};

/** Names and notes kept for several videos. A dubbing gets a copy of them. */
export interface NameSet {
  id: string;
  name: string;
  language: DubbingLanguage;
  names: VideoName[];
  notes: string;
}

/** These resolve to the sets of all languages. */
export const listNameSets = () => invoke<NameSet[]>("list_name_sets");
/** Takes the place of the one with the same name and language. */
export const saveNameSet = (set: Omit<NameSet, "id">) => invoke<NameSet[]>("save_name_set", { set });
export const deleteNameSet = (id: string) => invoke<NameSet[]>("delete_name_set", { id });
