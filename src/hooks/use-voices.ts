import { useCallback, useEffect, useState } from "react";
import { toast } from "sonner";
import { useStoredState } from "@/hooks/use-stored-state";
import { listVoices, markVoice, renameVoice, type Voice, type VoiceMarks } from "@/lib/api";
import { errorMessage } from "@/lib/format";

const isVoiceId = (value: unknown): value is string | null => value === null || typeof value === "string";

export interface Voices {
  voices: Voice[];
  selected: Voice | undefined;
  select: (id: string) => void;
  /** Reloads the list; the first call also starts the speech engine. */
  reload: () => Promise<void>;
  /** Tells the user when it fails, and resolves to whether it worked. */
  mark: (id: string, marks: VoiceMarks) => Promise<boolean>;
  /** Tells the user when it fails. An empty name brings back the one a voice came with. */
  rename: (voice: Voice, name: string) => Promise<void>;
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

  // Not read from the engine again: that would wait for whatever it is reading aloud.
  const mark = useCallback(async (id: string, marks: VoiceMarks) => {
    try {
      await markVoice(id, marks);
      setVoices((list) => list.map((voice) => (voice.id === id ? { ...voice, ...marks } : voice)));
      return true;
    } catch (e) {
      toast.error(errorMessage(e));
      return false;
    }
  }, []);

  const rename = useCallback(
    async (voice: Voice, name: string) => {
      try {
        await renameVoice(voice.id, name);
        // The engine keeps the names of the user's own voices.
        if (voice.custom) return await reload();
        const usual = voice.originalName ?? voice.name;
        const now = name.trim().replace(/\s+/g, " ") || usual;
        setVoices((list) => list.map((v) => (v.id === voice.id ? { ...v, name: now, originalName: now === usual ? null : usual } : v)));
      } catch (e) {
        toast.error(errorMessage(e));
      }
    },
    [reload],
  );

  // Falls back to the default when the selected voice has been deleted.
  const selected = voices.find((v) => v.id === selectedId) ?? voices.find((v) => v.id === defaultId);
  return { voices, selected, select, reload, mark, rename, loading, error };
}
