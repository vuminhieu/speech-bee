/** Typed wrappers around the Rust commands in `src-tauri/src/downloads/commands.rs`. */
import { Channel, invoke } from "@tauri-apps/api/core";
import type { DeletedVideos, FinishedVideo } from "@/lib/dubbing-api";

export interface VideoInfo {
  title: string;
  width: number | null;
  height: number | null;
  seconds: number | null;
}

export interface Download {
  id: string;
  site: "youtube" | "x";
  url: string;
  folder: string;
  /** Null until the page of the video was read. */
  info: VideoInfo | null;
  /** Empty until it is finished. A post can have several videos. */
  files: string[];
  /** Why the last attempt failed. */
  error: string | null;
  /** Size of the files. Null before the end and when they are gone. */
  bytes: number | null;
}

export interface DownloadProgress {
  step: "reading" | "downloading" | "joining";
  info: VideoInfo | null;
  /** Finished fraction, 0 to 1. */
  share: number;
  bytes: number;
  total: number | null;
  /** Bytes in a second. */
  speed: number | null;
}

export interface DownloadTools {
  /** Names of tools that are not installed. */
  missing: string[];
  version: string | null;
}

export interface AddedLinks {
  downloads: Download[];
  /** IDs that have to be started. */
  start: string[];
  /** How many links were on the list already. */
  known: number;
  refused: { link: string; reason: string }[];
}

export const downloadTools = () => invoke<DownloadTools>("download_tools");
/** Returns the version that is installed now. */
export const updateDownloadTools = () => invoke<string>("update_download_tools");
export const listDownloads = () => invoke<{ folder: string; downloads: Download[] }>("list_downloads");
/** Returns null when the user closes the dialog. */
export const chooseDownloadFolder = () => invoke<string | null>("choose_download_folder");
/** Puts all links in a text on the list. */
export const addDownloads = (text: string) => invoke<AddedLinks>("add_downloads", { text });

/** Waits for a free place, then downloads. The result has files, an error, or neither when it was stopped. */
export function runDownload(id: string, onProgress: (progress: DownloadProgress) => void) {
  const channel = new Channel<DownloadProgress>();
  channel.onmessage = onProgress;
  return invoke<Download>("run_download", { id, onProgress: channel });
}

export const stopDownload = (id: string) => invoke<void>("stop_download", { id });
/** Finished videos stay on the disk. */
export const removeDownload = (id: string) => invoke<void>("remove_download", { id });
export const downloadedVideos = (id: string) => invoke<FinishedVideo[]>("downloaded_videos", { id });
/** Moves the files to the recycle bin. */
export const deleteDownload = (id: string) => invoke<DeletedVideos>("delete_download", { id });
export const showDownload = (id: string) => invoke<void>("show_download", { id });
export const playDownload = (id: string) => invoke<void>("play_download", { id });
