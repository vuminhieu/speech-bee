/** Typed wrappers around the settings and word commands in `src-tauri/src/saved/commands.rs`. */
import { invoke } from "@tauri-apps/api/core";
import type { Clip } from "@/lib/api";
import type { Settings } from "@/lib/settings";
import type { Word } from "@/lib/word-list";

declare global {
  interface Window {
    /** Set by the app before the page starts, see `src-tauri/src/lib.rs`. */
    __SPEECH_BEE_SETTINGS__?: Settings;
  }
}

/** Leaves alone what is null. */
export const saveSettings = (settings: Settings) => invoke<void>("save_settings", { settings });

export interface WordList {
  words: Word[];
  /** Why changes cannot be saved. */
  notice: string | null;
}

/** Without an id it is a new word. */
export type WordInput = Pick<Word, "written" | "spoken" | "english" | "enabled"> & { id: string | null };

export const listWords = () => invoke<WordList>("list_words");
export const saveWord = (word: WordInput) => invoke<WordList>("save_word", { word });
/** Words that come with the app are only read as before again. */
export const deleteWord = (id: string) => invoke<WordList>("delete_word", { id });
/** Reads the text in a sentence, just as it is written here. */
export const previewWord = (voice: string, text: string, english: boolean) => invoke<Clip>("preview_word", { voice, text, english });
