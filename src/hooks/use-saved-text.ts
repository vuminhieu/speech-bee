import { useEffect, useRef, useState } from "react";

/**
 * Text the user types over a saved one. `save` belongs on blur; `store` resolves to false when it could not be saved.
 * `oneLine` takes out line breaks, and brings the saved text back instead of an empty one.
 */
export function useSavedText(saved: string, store: (text: string) => Promise<boolean>, oneLine = false) {
  const [text, setText] = useState(saved);
  /** What the project has or is about to have. */
  const sent = useRef(saved);
  useEffect(() => {
    const before = sent.current;
    sent.current = saved;
    // Words typed since then are newer than this answer.
    setText((text) => (text === before ? saved : text));
  }, [saved]);

  const save = async () => {
    const typed = text.trim();
    const next = oneLine ? typed.replace(/\s+/g, " ") || sent.current : typed;
    setText(next);
    if (next === sent.current) return;
    sent.current = next;
    if (!(await store(next)) && sent.current === next) sent.current = saved;
  };
  return { text, setText, save };
}
