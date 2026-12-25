/** Choices from the settings screen. */
export type ThemeChoice = "light" | "dark" | "system";
export type TextSize = "small" | "normal" | "large";
export type MotionChoice = "full" | "system" | "reduced";

/** Size of the root element in pixels. Everything measured in rem grows and shrinks with it. */
export const ROOT_PIXELS: Record<TextSize, number> = { small: 15, normal: 16, large: 18 };

/** Null is what was never chosen. The same as `Settings` in `src-tauri/src/saved/settings.rs`. */
export interface Settings {
  theme: ThemeChoice | null;
  autoUpdateCheck: boolean | null;
  /** Id of the voice new dubbings start with. */
  dubbingVoice: string | null;
  textSize: TextSize | null;
  motion: MotionChoice | null;
}

/** What earlier versions kept in `localStorage`, as it is written there. */
export type OldSettings = Record<"theme" | "autoUpdateCheck", string | null>;

export interface StartSettings {
  theme: ThemeChoice;
  autoUpdateCheck: boolean;
  dubbingVoice: string | null;
  textSize: TextSize;
  motion: MotionChoice;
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
    dubbingVoice: saved?.dubbingVoice ?? null,
    textSize: saved?.textSize ?? "normal",
    motion: saved?.motion ?? "system",
    toMove: theme !== null || autoUpdateCheck !== null ? { theme, autoUpdateCheck, dubbingVoice: null, textSize: null, motion: null } : null,
  };
}
