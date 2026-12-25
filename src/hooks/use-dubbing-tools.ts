import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { cancelDubbingTools, type DubbingLanguage, type DubbingTools, dubbingTools, installDubbingTools, type ToolsProgress } from "@/lib/dubbing-api";
import { errorMessage } from "@/lib/format";

/** The tools and models for dubbing, which are too large for the installer: what every video needs, or what Chinese ones need on top. */
export function useDubbingTools(language: DubbingLanguage) {
  const [status, setStatus] = useState<DubbingTools | null>(null);
  /** Null when nothing is being installed. */
  const [progress, setProgress] = useState<ToolsProgress | null>(null);
  const [secondsLeft, setSecondsLeft] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const busy = useRef(false);

  const load = useCallback(async () => {
    try {
      setStatus(await dubbingTools(language));
    } catch (e) {
      setError(errorMessage(e));
    }
  }, [language]);
  useEffect(() => void load(), [load]);

  const install = async () => {
    if (busy.current || !status) return;
    busy.current = true;
    setError(null);
    setSecondsLeft(null);
    setProgress({ totalBytes: status.totalBytes, doneBytes: status.doneBytes });
    const started = performance.now();
    try {
      const done = await installDubbingTools(language, (next) => {
        setProgress(next);
        const [seconds, bytes] = [(performance.now() - started) / 1000, next.doneBytes - status.doneBytes];
        // Early guesses jump around too much to be of use.
        if (seconds > 10 && bytes > 0) setSecondsLeft(((next.totalBytes - next.doneBytes) / bytes) * seconds);
      });
      if (done) toast.success(language === "chinese" ? "Đã sẵn sàng cho video tiếng Trung" : "Phần lồng tiếng video đã sẵn sàng");
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      await load();
      setProgress(null);
      busy.current = false;
    }
  };

  return { status, needed: (status?.missing.length ?? 0) > 0, progress, secondsLeft, error, install, stop: () => void cancelDubbingTools() };
}

export type DubbingToolsState = ReturnType<typeof useDubbingTools>;
