import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { type Clip, clipUrl, synthesize } from "@/lib/api";
import { errorMessage } from "@/lib/format";
import { claimPlayback, releasePlayback } from "@/lib/playback";

const PREVIEW_TEXT = "Xin chào, đây là giọng đọc của tôi.";

/** Samples made since the app opened, by voice id. The audio cache lives just as long. */
const samples = new Map<string, Clip>();

export interface Preview {
  voiceId: string;
  phase: "loading" | "playing";
}

export function useVoicePreview() {
  const [preview, setPreview] = useState<Preview | null>(null);
  const stopRef = useRef<(() => void) | null>(null);

  const toggle = useCallback(async (voiceId: string, isPlaying: boolean) => {
    if (isPlaying) {
      stopRef.current?.();
      return;
    }
    const audio = new Audio();
    let stopped = false;
    const stop = () => {
      if (stopped) return;
      stopped = true;
      audio.pause();
      releasePlayback(stop);
      setPreview((current) => (stopRef.current === stop ? null : current));
    };
    // Claimed before the sample exists, so leaving the screen also cancels a pending one.
    claimPlayback(stop);
    stopRef.current = stop;
    setPreview({ voiceId, phase: "loading" });
    try {
      const clip = samples.get(voiceId) ?? (await synthesize(PREVIEW_TEXT, voiceId, 1))?.clip;
      // No sample when the user cancelled a reading at the same moment.
      if (!clip) return stop();
      samples.set(voiceId, clip);
      if (stopped) return;
      audio.src = clipUrl(clip);
      audio.onended = stop;
      await audio.play();
      if (!stopped) setPreview({ voiceId, phase: "playing" });
    } catch (e) {
      if (stopped) return;
      samples.delete(voiceId);
      stop();
      toast.error(errorMessage(e));
    }
  }, []);

  useEffect(() => () => stopRef.current?.(), []);

  return { preview, toggle };
}
