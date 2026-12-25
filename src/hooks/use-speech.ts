import { useState } from "react";
import { toast } from "sonner";
import { cancelSpeech, type Speech, type SpeechProgress, synthesize, type Voice } from "@/lib/api";
import { errorMessage } from "@/lib/format";

/** A reading being made. */
export interface RunningSpeech {
  /** Known once the first part starts. */
  progress: SpeechProgress | null;
  /** Known once the first part is finished. */
  secondsLeft: number | null;
  cancelling: boolean;
}

export function useSpeech() {
  const [running, setRunning] = useState<RunningSpeech | null>(null);
  const [error, setError] = useState<string | null>(null);

  /** Resolves to null when cancelled or failed. */
  const speak = async (text: string, voice: Voice, speed: number): Promise<Speech | null> => {
    const started = performance.now();
    setRunning({ progress: null, secondsLeft: null, cancelling: false });
    setError(null);
    try {
      const speech = await synthesize(text, voice.id, speed, voice.name, (progress) => {
        const elapsed = (performance.now() - started) / 1000;
        const secondsLeft = progress.share > 0 ? (elapsed / progress.share) * (1 - progress.share) : null;
        setRunning((previous) => previous && { ...previous, progress, secondsLeft });
      });
      if (!speech) toast("Đã hủy, văn bản vẫn còn nguyên");
      return speech;
    } catch (e) {
      setError(errorMessage(e));
      return null;
    } finally {
      setRunning(null);
    }
  };

  const cancel = () => {
    setRunning((previous) => previous && { ...previous, cancelling: true });
    void cancelSpeech();
  };

  return { running, error, speak, cancel };
}
