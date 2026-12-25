import { useEffect, useRef, useState } from "react";

const SAVED_SHOWN_MS = 2000;

/**
 * Text the user types over a saved one. `save` belongs on blur; `store` resolves to false when it could not be saved.
 * `justSaved` is true for a moment after that, and `restore` takes back what was typed since. `oneLine` takes out line breaks, and brings the saved text back instead of an empty one.
 */
export function useSavedText(saved: string, store: (text: string) => Promise<boolean>, oneLine = false) {
  const [text, setText] = useState(saved);
  const [justSaved, setJustSaved] = useState(false);
  /** What the project has or is about to have. */
  const sent = useRef(saved);
  useEffect(() => {
    const before = sent.current;
    sent.current = saved;
    // Words typed since then are newer than this answer.
    setText((text) => (text === before ? saved : text));
  }, [saved]);

  useEffect(() => {
    if (!justSaved) return;
    const timer = setTimeout(() => setJustSaved(false), SAVED_SHOWN_MS);
    return () => clearTimeout(timer);
  }, [justSaved]);

  const save = async () => {
    const typed = text.trim();
    const next = oneLine ? typed.replace(/\s+/g, " ") || sent.current : typed;
    setText(next);
    if (next === sent.current) return;
    sent.current = next;
    const isStored = await store(next);
    if (!isStored && sent.current === next) sent.current = saved;
    setJustSaved(isStored);
  };
  const restore = () => setText(sent.current);
  return { text, setText, save, restore, justSaved };
}
