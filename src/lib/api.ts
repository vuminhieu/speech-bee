/** Typed wrappers around the Rust commands in `src-tauri/src/commands.rs`. */
import { Channel, convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { SavedReading, SavedTranscript } from "@/lib/saved-api";

export type Region = "Bắc" | "Trung" | "Nam";

export type VoiceStyle = "tu_nhien" | "tin_tuc" | "doc_truyen";

export interface Voice {
  id: string;
  name: string;
  /** What it was called before the user gave it another name. Only for voices that come with the app. */
  originalName: string | null;
  gender: "male" | "female" | null;
  region: Region | null;
  style: VoiceStyle | null;
  /** Made by the user. */
  custom: boolean;
  favorite: boolean;
  /** Not offered where a voice is chosen. */
  hidden: boolean;
}

export interface VoiceList {
  voices: Voice[];
  defaultId: string | null;
}

/** An audio file of the app; play it through `clipUrl`. */
export interface Clip {
  path: string;
  seconds: number;
  /** Outline of the audio, 0 to 1, for drawing it without loading the file. */
  peaks: number[];
}

export interface Speech {
  clip: Clip;
  elapsedSeconds: number;
  /** Only when it was to be saved. */
  reading: SavedReading | null;
  /** Why it will be gone when the app closes. */
  notSaved: string | null;
}

/** Long text is read in parts. */
export interface SpeechProgress {
  done: number;
  total: number;
  /** Finished fraction of the text, 0 to 1. */
  share: number;
}

/** Text taken from a Word or plain text file. */
export interface TextDocument {
  name: string;
  text: string;
  /** The letters as stored, when they were converted from a font older than Unicode. */
  originalText: string | null;
  /** Written with an old font that cannot be converted. */
  legacyFont: boolean;
}

export type SttModel = "vietNote" | "vietAsr";

export interface Segment {
  start: number;
  end: number;
  text: string;
}

export interface Transcript {
  segments: Segment[];
  audioSeconds: number;
  elapsedSeconds: number;
}

export interface AppStatus {
  dataFolder: string;
  ttsInstalled: boolean;
  sttInstalled: SttModel[];
}

export const clipUrl = (clip: Clip) => convertFileSrc(clip.path);

export const appStatus = () => invoke<AppStatus>("app_status");
export const listVoices = () => invoke<VoiceList>("list_voices");
export const cancelSpeech = () => invoke<void>("cancel_speech");
export const prepareReference = (path: string) => invoke<Clip>("prepare_reference", { path });
export const cloneVoice = (name: string, clip: Clip, start: number, end: number) =>
  invoke<Voice>("clone_voice", { name, clip: clip.path, start, end });
export const readDocument = (path: string) => invoke<TextDocument>("read_document", { path });
/** Only the name; it still sounds and is found the same. An empty one brings back the name a voice came with. */
export const renameVoice = (id: string, name: string) => invoke<void>("rename_voice", { id, name });
export type VoiceMarks = Partial<Pick<Voice, "favorite" | "hidden">>;
export const markVoice = (id: string, marks: VoiceMarks) => invoke<void>("mark_voice", { id, ...marks });
export const deleteVoice = (id: string) => invoke<void>("delete_voice", { id });
/** Resolves to false when the user cancels the save dialog. */
export const exportAudio = (clip: Pick<Clip, "path">, fileName: string) =>
  invoke<boolean>("export_audio", { clip: clip.path, fileName });
export const exportText = (text: string, fileName: string) =>
  invoke<boolean>("export_text", { text, fileName });

/** Resolves to null when `cancelSpeech` was called meanwhile. */
export function synthesize(
  text: string,
  voice: string,
  speed: number,
  /** Saves the reading under this name of the voice. */
  saveAs: string | null = null,
  onProgress: (progress: SpeechProgress) => void = () => {},
) {
  const channel = new Channel<SpeechProgress>();
  channel.onmessage = onProgress;
  return invoke<Speech | null>("synthesize", { text, voice, speed, saveAs, onProgress: channel });
}

export function transcribe(path: string, model: SttModel, onProgress: (done: number) => void) {
  const channel = new Channel<number>();
  channel.onmessage = onProgress;
  return invoke<SavedTranscript & { notSaved: string | null }>("transcribe", { path, model, onProgress: channel });
}

/** The speech engine or one model, as this version of the app needs it. */
export interface AiComponent {
  id: string;
  name: string;
  version: string;
  state: "ready" | "outdated" | "missing";
  downloadBytes: number;
}

export interface AppUpdate {
  version: string;
  notes: string;
}

export type InstallProgress = { stage: "download"; share: number } | { stage: "apply" };

/** Rust commands in `src-tauri/src/updates.rs`. Downloads resolve to false when `cancelDownload` was called. */
export const aiComponentStatus = () => invoke<AiComponent[]>("ai_component_status");
export const checkAppUpdate = () => invoke<AppUpdate | null>("check_app_update");
export const cancelDownload = () => invoke<void>("cancel_download");
/** Closes the app and opens the new version. */
export const installAppUpdate = () => invoke<void>("install_app_update");

export function installAiComponents(onProgress: (progress: InstallProgress) => void) {
  const channel = new Channel<InstallProgress>();
  channel.onmessage = onProgress;
  return invoke<boolean>("install_ai_components", { onProgress: channel });
}

export function downloadAppUpdate(onProgress: (share: number) => void) {
  const channel = new Channel<number>();
  channel.onmessage = onProgress;
  return invoke<boolean>("download_app_update", { onProgress: channel });
}
