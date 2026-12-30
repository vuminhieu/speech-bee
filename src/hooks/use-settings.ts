import { useCallback, useEffect, useState, useSyncExternalStore } from "react";
import { toast } from "sonner";
import { errorMessage } from "@/lib/format";
import type { LastStart } from "@/lib/dub-start";
import { type DubbingChoices, type MotionChoice, ROOT_PIXELS, type Settings, startSettings, type TextSize, type ThemeChoice } from "@/lib/settings";
import { saveSettings } from "@/lib/settings-api";

const OLD_KEYS = ["theme", "autoUpdateCheck"] as const;

const start = startSettings(window.__SPEECH_BEE_SETTINGS__, { theme: localStorage.getItem("theme"), autoUpdateCheck: localStorage.getItem("autoUpdateCheck") });
const systemDark = matchMedia("(prefers-color-scheme: dark)");

const systemCalm = matchMedia("(prefers-reduced-motion: reduce)");

const isDark = (choice: ThemeChoice) => (choice === "system" ? systemDark.matches : choice === "dark");
const showTheme = (dark: boolean) => document.documentElement.classList.toggle("dark", dark);

const isCalm = (choice: MotionChoice) => (choice === "system" ? systemCalm.matches : choice === "reduced");
/** `theme.css` takes the movement out of everything below. */
const showCalm = (calm: boolean) => document.documentElement.classList.toggle("calm", calm);

const showTextSize = (size: TextSize) => void (document.documentElement.style.fontSize = `${ROOT_PIXELS[size]}px`);

// Before anything is drawn.
showTheme(isDark(start.theme));
showTextSize(start.textSize);
showCalm(isCalm(start.motion));

const follow = (query: MediaQueryList) => (changed: () => void) => {
  query.addEventListener("change", changed);
  return () => query.removeEventListener("change", changed);
};
const followTheme = follow(systemDark);
const followCalm = follow(systemCalm);

const NOTHING: Settings = { theme: null, autoUpdateCheck: null, dubbingVoice: null, textSize: null, motion: null, dubbingChoices: null, dubbingStart: null };

/** They take effect at once, and are kept for the next start. */
export function useSettings() {
  const [theme, setTheme] = useState(start.theme);
  const [autoUpdateCheck, setAutoUpdateCheck] = useState(start.autoUpdateCheck);
  const [dubbingVoice, setDubbingVoice] = useState(start.dubbingVoice);
  const [textSize, setTextSize] = useState(start.textSize);
  const [dubbingChoices, setDubbingChoices] = useState(start.dubbingChoices);
  const [dubbingStart, setDubbingStart] = useState(start.dubbingStart);
  const [motion, setMotion] = useState(start.motion);
  const dark = useSyncExternalStore(followTheme, () => isDark(theme));
  const calm = useSyncExternalStore(followCalm, () => isCalm(motion));

  useEffect(() => void showTheme(dark), [dark]);
  useEffect(() => void showCalm(calm), [calm]);

  useEffect(() => {
    if (!start.toMove) return;
    const moving = start.toMove;
    start.toMove = null;
    // When this fails they stay where they are, for the next start.
    saveSettings(moving).then(() => OLD_KEYS.forEach((key) => localStorage.removeItem(key)), () => undefined);
  }, []);

  const save = useCallback((part: Partial<Settings>) => {
    saveSettings({ ...NOTHING, ...part }).catch((e: unknown) => toast.error(`Lựa chọn này chỉ dùng đến khi đóng ứng dụng. ${errorMessage(e)}`));
  }, []);

  return {
    theme,
    /** What `theme` comes to now. */
    shownTheme: dark ? ("dark" as const) : ("light" as const),
    chooseTheme: (next: ThemeChoice) => {
      setTheme(next);
      save({ theme: next });
    },
    autoUpdateCheck,
    chooseAutoUpdateCheck: (next: boolean) => {
      setAutoUpdateCheck(next);
      save({ autoUpdateCheck: next });
    },
    /** Null until the user chose one. */
    dubbingVoice,
    chooseDubbingVoice: (id: string) => {
      setDubbingVoice(id);
      save({ dubbingVoice: id });
    },
    /** What new dubbings start with, besides the voice. */
    dubbingChoices,
    keepDubbingChoices: (next: DubbingChoices) => {
      setDubbingChoices(next);
      save({ dubbingChoices: next });
    },
    /** Source language and words source of the last dubbing that actually started, or null. */
    dubbingStart,
    keepDubbingStart: (next: LastStart) => {
      setDubbingStart(next);
      save({ dubbingStart: next });
    },
    textSize,
    chooseTextSize: (next: TextSize) => {
      setTextSize(next);
      showTextSize(next);
      save({ textSize: next });
    },
    motion,
    /** What `motion` comes to now. */
    calm,
    chooseMotion: (next: MotionChoice) => {
      setMotion(next);
      save({ motion: next });
    },
  };
}

export type SettingsState = ReturnType<typeof useSettings>;
