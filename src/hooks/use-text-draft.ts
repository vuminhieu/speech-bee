import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";

const KEY = "speakDraft";
const SAVE_DELAY_MS = 500;
/** Browser storage holds about five times this. */
const MAX_SAVED_CHARS = 1_000_000;

export interface Draft {
  text: string;
  /** The file the text came from. */
  fileName: string | null;
}

const EMPTY: Draft = { text: "", fileName: null };

function load(): Draft {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "null") as Partial<Draft> | null;
    if (typeof saved?.text !== "string") return EMPTY;
    return { text: saved.text, fileName: typeof saved.fileName === "string" ? saved.fileName : null };
  } catch {
    return EMPTY;
  }
}

/** The text being worked on, still there after a restart. */
export function useTextDraft() {
  const [draft, setDraft] = useState(load);
  const unsaved = useRef<Draft | null>(null);
  const warned = useRef(false);

  const save = useCallback(() => {
    const next = unsaved.current;
    if (!next) return;
    unsaved.current = null;
    try {
      // An outdated draft would be worse than none.
      localStorage.removeItem(KEY);
      if (next.text === "") return;
      if (next.text.length > MAX_SAVED_CHARS) throw new Error("too long");
      localStorage.setItem(KEY, JSON.stringify(next));
    } catch {
      if (!warned.current) toast.warning("Văn bản này quá dài để tự lưu, sẽ mất khi đóng ứng dụng.");
      warned.current = true;
    }
  }, []);

  const update = useCallback((next: Draft) => {
    unsaved.current = next;
    setDraft(next);
  }, []);

  useEffect(() => {
    const timer = setTimeout(save, SAVE_DELAY_MS);
    return () => clearTimeout(timer);
  }, [draft, save]);

  useEffect(() => {
    window.addEventListener("pagehide", save);
    return () => window.removeEventListener("pagehide", save);
  }, [save]);

  return [draft, update] as const;
}
