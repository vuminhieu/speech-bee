import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { errorMessage } from "@/lib/format";
import { deleteWord, listWords, saveWord, type WordInput, type WordList } from "@/lib/settings-api";
import type { Word } from "@/lib/word-list";

/** How the user wants words to be read. */
export function useWords(onChanged: () => void) {
  const [list, setList] = useState<WordList | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** One change after another, so that a slow answer does not bring back an older list. */
  const last = useRef<Promise<unknown>>(Promise.resolve());

  const load = useCallback(async () => {
    try {
      setList(await listWords());
      setError(null);
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);
  useEffect(() => void load(), [load]);

  /** Fails with a message for the user. */
  const change = (request: () => Promise<WordList>) => {
    const next = last.current.then(async () => {
      const changed = await request();
      setList(changed);
      onChanged();
      return changed;
    });
    last.current = next.catch(() => undefined);
    return next;
  };
  const save = (word: WordInput) => change(() => saveWord(word));
  const tell = (e: unknown) => void toast.error(errorMessage(e));

  return {
    list,
    error,
    load,
    save,
    use: (word: Word, enabled: boolean) => void save({ ...word, enabled }).catch(tell),
    /** Can be taken back while the message is there. */
    remove: async (word: Word) => {
      try {
        await change(() => deleteWord(word.id));
        const undo = () => void save({ ...word, id: word.builtIn ? word.id : null }).catch(tell);
        const message = word.builtIn ? `“${word.written}” lại đọc như ban đầu` : `Đã xóa “${word.written}”`;
        toast(message, { duration: 8000, action: { label: "Hoàn tác", onClick: undo } });
      } catch (e) {
        tell(e);
      }
    },
  };
}

export type WordsState = ReturnType<typeof useWords>;
