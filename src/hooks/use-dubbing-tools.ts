import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { cancelDubbingTools, type DubbingLanguage, type DubbingTools, dubbingTools, installDubbingTools, type ToolSet, type ToolsProgress } from "@/lib/dubbing-api";
import { errorMessage } from "@/lib/format";

const READY: Record<ToolSet, string> = {
  english: "Phần lồng tiếng video đã sẵn sàng",
  chinese: "Đã sẵn sàng cho video tiếng Trung",
  japanese: "Đã sẵn sàng cho video tiếng Nhật",
  screenText: "Đã sẵn sàng đọc phụ đề trong video",
};

/** The tools and models for dubbing, which are too large for the installer: what every video needs, what Chinese or Japanese ones need on top, or what reads subtitles in the picture. */
export function useDubbingTools(set: ToolSet) {
  const [status, setStatus] = useState<DubbingTools | null>(null);
  /** Null when nothing is being installed. */
  const [progress, setProgress] = useState<ToolsProgress | null>(null);
  const [secondsLeft, setSecondsLeft] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const busy = useRef(false);

  const load = useCallback(async () => {
    try {
      setStatus(await dubbingTools(set));
    } catch (e) {
      setError(errorMessage(e));
    }
  }, [set]);
  useEffect(() => void load(), [load]);

  const install = async () => {
    if (busy.current || !status) return;
    busy.current = true;
    setError(null);
    setSecondsLeft(null);
    setProgress({ totalBytes: status.totalBytes, doneBytes: status.doneBytes });
    const started = performance.now();
    try {
      const done = await installDubbingTools(set, (next) => {
        setProgress(next);
        const [seconds, bytes] = [(performance.now() - started) / 1000, next.doneBytes - status.doneBytes];
        // Early guesses jump around too much to be of use.
        if (seconds > 10 && bytes > 0) setSecondsLeft(((next.totalBytes - next.doneBytes) / bytes) * seconds);
      });
      if (done) toast.success(READY[set]);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      await load();
      setProgress(null);
      busy.current = false;
    }
  };

  return { status, needed: (status?.missing.length ?? 0) > 0, progress, secondsLeft, error, install, reload: load, stop: () => void cancelDubbingTools() };
}

export type DubbingToolsState = ReturnType<typeof useDubbingTools>;

/** English needs nothing more than every video. */
export type LanguageTools = Record<Exclude<DubbingLanguage, "english">, DubbingToolsState>;

export const toolsFor = (tools: LanguageTools, language: DubbingLanguage | null) => (language === null || language === "english" ? null : tools[language]);

/** Also while that is not known yet. */
export function lacksToolsFor(tools: LanguageTools, language: DubbingLanguage | null) {
  const own = toolsFor(tools, language);
  return own !== null && (!own.status || own.needed);
}
