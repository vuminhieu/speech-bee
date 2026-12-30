import type { DubbingSettings } from "@/lib/dubbing-api";
import { USUAL_LOOK } from "./dub-look.ts";
import type { LastStart } from "./dub-start.ts";

/** Choices from the settings screen. */
export type ThemeChoice = "light" | "dark" | "system";
export type TextSize = "small" | "normal" | "large";
export type MotionChoice = "full" | "system" | "reduced";

/** Size of the root element in pixels. Everything measured in rem grows and shrinks with it. */
export const ROOT_PIXELS: Record<TextSize, number> = { small: 15, normal: 16, large: 18 };

/** What the last new dubbing was started with. Names and notes belong to one video, and the voice has a choice of its own. */
export type DubbingChoices = Pick<DubbingSettings, "kind" | "originalVoice" | "adds" | "burnSubtitles" | "look">;

const USUAL_CHOICES: DubbingChoices = { kind: "film", originalVoice: "quiet", adds: "both", burnSubtitles: true, look: USUAL_LOOK };

/** Null is what was never chosen. The same as `Settings` in `src-tauri/src/saved/settings.rs`. */
export interface Settings {
  theme: ThemeChoice | null;
  autoUpdateCheck: boolean | null;
  /** Id of the voice new dubbings start with. */
  dubbingVoice: string | null;
  textSize: TextSize | null;
  motion: MotionChoice | null;
  dubbingChoices: DubbingChoices | null;
  dubbingStart: LastStart | null;
}

/** What earlier versions kept in `localStorage`, as it is written there. */
export type OldSettings = Record<"theme" | "autoUpdateCheck", string | null>;

export interface StartSettings {
  theme: ThemeChoice;
  autoUpdateCheck: boolean;
  dubbingVoice: string | null;
  textSize: TextSize;
  motion: MotionChoice;
  dubbingChoices: DubbingChoices;
  dubbingStart: LastStart | null;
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
    dubbingChoices: saved?.dubbingChoices ?? USUAL_CHOICES,
    dubbingStart: saved?.dubbingStart ?? null,
    toMove: theme !== null || autoUpdateCheck !== null ? { theme, autoUpdateCheck, dubbingVoice: null, textSize: null, motion: null, dubbingChoices: null, dubbingStart: null } : null,
  };
}
