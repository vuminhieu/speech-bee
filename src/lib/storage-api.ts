/** Rust commands in `src-tauri/src/storage.rs`. */
import { invoke } from "@tauri-apps/api/core";
import type { StorageItem } from "@/lib/storage-items";

export interface StorageUsage {
  items: StorageItem[];
  /** Sound files that no reading in the list belongs to. */
  unlistedBytes: number;
  /** Null when the drive does not tell. */
  freeBytes: number | null;
  folder: string;
  /** What is wrong with the saved data. */
  notice: string | null;
}

export const storageUsage = () => invoke<StorageUsage>("storage_usage");
export const showDataFolder = () => invoke<void>("show_data_folder");
