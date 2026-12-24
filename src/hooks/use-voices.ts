import { useCallback, useEffect, useState } from "react";
import { useStoredState } from "@/hooks/use-stored-state";
import { listVoices, type Voice } from "@/lib/api";
import { errorMessage } from "@/lib/format";

const isVoiceId = (value: unknown): value is string | null => value === null || typeof value === "string";

export interface Voices {
  voices: Voice[];
  selected: Voice | undefined;
  select: (id: string) => void;
  /** Reloads the list; the first call also starts the speech engine. */
  reload: () => Promise<void>;
  loading: boolean;
  error: string | null;
}

export function useVoices(): Voices {
  const [voices, setVoices] = useState<Voice[]>([]);
  const [selectedId, select] = useStoredState("voice", null, isVoiceId);
  const [defaultId, setDefaultId] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    setLoading(true);
    try {
      const list = await listVoices();
      setVoices(list.voices);
      setDefaultId(list.defaultId);
      setError(null);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => void reload(), [reload]);

  // Falls back to the default when the selected voice has been deleted.
  const selected = voices.find((v) => v.id === selectedId) ?? voices.find((v) => v.id === defaultId);
  return { voices, selected, select, reload, loading, error };
}
