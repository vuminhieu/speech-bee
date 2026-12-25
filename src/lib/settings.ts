/** Choices from the settings screen. */
export type ThemeChoice = "light" | "dark" | "system";

/** Null is what was never chosen. The same as `Settings` in `src-tauri/src/saved/settings.rs`. */
export interface Settings {
  theme: ThemeChoice | null;
  autoUpdateCheck: boolean | null;
}

/** What earlier versions kept in `localStorage`, as it is written there. */
export type OldSettings = Record<keyof Settings, string | null>;

export interface StartSettings {
  theme: ThemeChoice;
  autoUpdateCheck: boolean;
  /** Choices of an earlier version that still have to be saved in the new place. */
  toMove: Settings | null;
}

export function startSettings(saved: Settings | undefined, old: OldSettings): StartSettings {
  const theme = !saved?.theme && (old.theme === "light" || old.theme === "dark") ? old.theme : null;
  const isKnown = old.autoUpdateCheck === "true" || old.autoUpdateCheck === "false";
  const autoUpdateCheck = (saved?.autoUpdateCheck ?? null) === null && isKnown ? old.autoUpdateCheck === "true" : null;
  return {
    theme: saved?.theme ?? theme ?? "system",
    autoUpdateCheck: saved?.autoUpdateCheck ?? autoUpdateCheck ?? true,
    toMove: theme !== null || autoUpdateCheck !== null ? { theme, autoUpdateCheck } : null,
  };
}
