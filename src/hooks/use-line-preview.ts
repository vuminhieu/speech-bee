import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { clipUrl } from "@/lib/api";
import { previewDubbingLine } from "@/lib/dubbing-api";
import { errorMessage } from "@/lib/format";
import { claimPlayback, releasePlayback } from "@/lib/playback";

export interface LinePreview {
  index: number;
  phase: "loading" | "playing";
}

/** Reads single lines aloud. Asking for the one that is playing stops it. */
export function useLinePreview(voice: string) {
  const [preview, setPreview] = useState<LinePreview | null>(null);
  const playing = useRef<{ index: number; stop: () => void } | null>(null);

  const toggle = useCallback(
    async (index: number, text: string) => {
      const same = playing.current?.index === index;
      playing.current?.stop();
      if (same) return;
      const audio = new Audio();
      let stopped = false;
      const stop = () => {
        if (stopped) return;
        stopped = true;
        audio.pause();
        releasePlayback(stop);
        playing.current = null;
        setPreview(null);
      };
      claimPlayback(stop);
      playing.current = { index, stop };
      setPreview({ index, phase: "loading" });
      try {
        const clip = await previewDubbingLine(text, voice);
        if (stopped) return;
        audio.src = clipUrl(clip);
        audio.onended = stop;
        await audio.play();
        if (!stopped) setPreview({ index, phase: "playing" });
      } catch (e) {
        if (stopped) return;
        stop();
        toast.error(errorMessage(e));
      }
    },
    [voice],
  );

  useEffect(() => () => playing.current?.stop(), []);

  return { preview, toggle };
}
