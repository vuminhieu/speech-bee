import { useCallback, useEffect, useState, useSyncExternalStore } from "react";
import { toast } from "sonner";
import { errorMessage } from "@/lib/format";
import { type Settings, startSettings, type ThemeChoice } from "@/lib/settings";
import { saveSettings } from "@/lib/settings-api";

const OLD_KEYS = ["theme", "autoUpdateCheck"] as const;

const start = startSettings(window.__SPEECH_BEE_SETTINGS__, { theme: localStorage.getItem("theme"), autoUpdateCheck: localStorage.getItem("autoUpdateCheck") });
const systemDark = matchMedia("(prefers-color-scheme: dark)");

const isDark = (choice: ThemeChoice) => (choice === "system" ? systemDark.matches : choice === "dark");
const showTheme = (dark: boolean) => document.documentElement.classList.toggle("dark", dark);

// Before anything is drawn.
showTheme(isDark(start.theme));

function followSystem(changed: () => void) {
  systemDark.addEventListener("change", changed);
  return () => systemDark.removeEventListener("change", changed);
}

const NOTHING: Settings = { theme: null, autoUpdateCheck: null, dubbingVoice: null };

/** They take effect at once, and are kept for the next start. */
export function useSettings() {
  const [theme, setTheme] = useState(start.theme);
  const [autoUpdateCheck, setAutoUpdateCheck] = useState(start.autoUpdateCheck);
  const [dubbingVoice, setDubbingVoice] = useState(start.dubbingVoice);
  const dark = useSyncExternalStore(followSystem, () => isDark(theme));

  useEffect(() => void showTheme(dark), [dark]);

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
  };
}

export type SettingsState = ReturnType<typeof useSettings>;
