import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { type Clip, clipUrl } from "@/lib/api";
import { errorMessage } from "@/lib/format";
import { claimPlayback, releasePlayback } from "@/lib/playback";

export interface ClipPreview {
  /** Tells apart what can be listened to in one place. */
  key: string | number;
  phase: "loading" | "playing";
}

/** Makes short samples and plays them. Asking for the one that is playing stops it. */
export function useClipPreview() {
  const [preview, setPreview] = useState<ClipPreview | null>(null);
  const playing = useRef<{ key: ClipPreview["key"]; stop: () => void } | null>(null);

  const toggle = useCallback(
    async (key: ClipPreview["key"], make: () => Promise<Clip>) => {
      const same = playing.current?.key === key;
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
      playing.current = { key, stop };
      setPreview({ key, phase: "loading" });
      try {
        const clip = await make();
        if (stopped) return;
        audio.src = clipUrl(clip);
        audio.onended = stop;
        await audio.play();
        if (!stopped) setPreview({ key, phase: "playing" });
      } catch (e) {
        if (stopped) return;
        stop();
        toast.error(errorMessage(e));
      }
    },
    [],
  );

  useEffect(() => () => playing.current?.stop(), []);

  return { preview, toggle };
}
