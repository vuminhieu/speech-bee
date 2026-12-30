import { useCallback, useEffect, useRef, useState } from "react";
import {
  type LineTextField,
  nextEditOrder,
  notifyFieldDiscarded,
  notifyFieldSaved,
  prepareFieldSave,
  reconcileSavedText,
  registerTyped,
  type TypedEntry,
} from "@/lib/unsaved-text";

const SAVED_SHOWN_MS = 2000;

/**
 * Text the user types over a saved one. `save` belongs on blur and returns whether the text was stored;
 * `store` resolves to false when it could not be saved. `justSaved` is true for a moment after that,
 * and `restore` takes back what was typed since. `oneLine` takes out line breaks, and brings the saved
 * text back instead of an empty one. `line` is the 1-based line number reported if saving fails on close,
 * `isFocused` preserves trailing spaces while typing, and `field` links sibling editors of the same line+field.
 */
export function useSavedText(
  saved: string,
  store: (text: string) => Promise<boolean>,
  oneLine = false,
  line?: number,
  isFocused?: () => boolean,
  field?: LineTextField,
) {
  const fieldKey = line !== undefined && field !== undefined ? `line:${line - 1}:${field}` : undefined;
  const [text, setText] = useState(saved);
  const [justSaved, setJustSaved] = useState(false);
  /** Text currently being sent to Rust, kept in state so the field stays registered even if reverted on screen mid-save. */
  const [savingText, setSavingText] = useState<string | null>(null);
  /** What the project has or is about to have. */
  const sent = useRef(saved);
  const savedRef = useRef(saved);
  savedRef.current = saved;
  const textRef = useRef(text);
  textRef.current = text;
  const storeRef = useRef(store);
  storeRef.current = store;
  const oneLineRef = useRef(oneLine);
  oneLineRef.current = oneLine;
  const isFocusedRef = useRef(isFocused);
  isFocusedRef.current = isFocused;
  const fieldKeyRef = useRef(fieldKey);
  fieldKeyRef.current = fieldKey;
  /** Currently registered dirty entry, passed as `sender` when notifying sibling editors. */
  const entryRef = useRef<TypedEntry | null>(null);
  /** Monotonic order of the last user edit in this field, so older sibling saves never overwrite newer edits. */
  const lastEdited = useRef(0);
  /** Active save promise so a concurrent close-time save awaits its real outcome instead of returning true. */
  const inFlight = useRef<{ text: string; promise: Promise<boolean> } | null>(null);

  useEffect(() => {
    const inFlightText = inFlight.current?.text ?? null;
    if (inFlightText !== null && inFlightText !== saved) return;
    const before = sent.current;
    const current = textRef.current;
    const reconciled = reconcileSavedText({ current, before, saved, inFlightText });
    sent.current = reconciled.sent;
    if (reconciled.text !== current) {
      textRef.current = reconciled.text;
      setText(reconciled.text);
    }
  }, [saved]);

  useEffect(() => {
    if (!justSaved) return;
    const timer = setTimeout(() => setJustSaved(false), SAVED_SHOWN_MS);
    return () => clearTimeout(timer);
  }, [justSaved]);

  const setTyped = useCallback((next: string | ((prev: string) => string)) => {
    if (typeof next === "string") {
      if (next !== textRef.current) lastEdited.current = nextEditOrder();
      textRef.current = next;
      setText(next);
      return;
    }
    setText((prev) => {
      const value = next(prev);
      if (value !== prev) lastEdited.current = nextEditOrder();
      textRef.current = value;
      return value;
    });
  }, []);

  const adoptSiblingSave = useCallback((savedText: string) => {
    // Only older text is ever replaced (see `notifyFieldSaved`), so this is safe even with the cursor here.
    if (inFlight.current !== null) return;
    sent.current = savedText;
    textRef.current = savedText;
    setText(savedText);
  }, []);

  const save = useCallback(async (): Promise<boolean> => {
    const focused = isFocusedRef.current?.() ?? false;
    const { toSend: next, screenText } = prepareFieldSave({
      current: textRef.current,
      sent: sent.current,
      oneLine: oneLineRef.current,
      focused,
    });
    if (screenText !== textRef.current) {
      textRef.current = screenText;
      setText(screenText);
    }
    if (inFlight.current !== null && inFlight.current.text === next) {
      return inFlight.current.promise;
    }
    if (next === sent.current) return true;
    const editedAt = lastEdited.current;
    sent.current = next;
    let settled = false;
    const promise = Promise.resolve()
      .then(() => storeRef.current(next))
      .then(
        (isStored) => {
          if (isStored) {
            if (fieldKeyRef.current) notifyFieldSaved(fieldKeyRef.current, next, entryRef.current ?? undefined, editedAt);
          } else if (sent.current === next) {
            sent.current = savedRef.current;
          }
          setJustSaved(isStored);
          return isStored;
        },
        () => {
          if (sent.current === next) sent.current = savedRef.current;
          setJustSaved(false);
          return false;
        },
      )
      .finally(() => {
        settled = true;
        if (inFlight.current?.promise === promise) {
          inFlight.current = null;
          setSavingText(null);
        }
      });
    if (!settled) {
      inFlight.current = { text: next, promise };
      setSavingText(next);
    }
    return promise;
  }, []);

  const restore = useCallback(() => {
    const baseline = inFlight.current ? savedRef.current : sent.current;
    const hadUnsaved = textRef.current !== baseline;
    textRef.current = baseline;
    setText(baseline);
    if (hadUnsaved && inFlight.current === null && fieldKeyRef.current) {
      notifyFieldDiscarded(fieldKeyRef.current, entryRef.current ?? undefined);
    }
  }, []);

  const needsSave = useCallback(() => {
    if (inFlight.current !== null) return true;
    return (
      prepareFieldSave({
        current: textRef.current,
        sent: sent.current,
        oneLine: oneLineRef.current,
        focused: false,
      }).toSend !== sent.current
    );
  }, []);

  const dirty = text !== saved || (savingText !== null && savingText !== text);
  useEffect(() => {
    if (!dirty) return;
    const entry: TypedEntry = {
      line,
      field,
      fieldKey,
      lastEditOrder: () => lastEdited.current,
      needsSave,
      save,
      onSiblingSaved: adoptSiblingSave,
    };
    entryRef.current = entry;
    const unregister = registerTyped(entry);
    return () => {
      if (entryRef.current === entry) entryRef.current = null;
      unregister();
    };
  }, [adoptSiblingSave, dirty, field, fieldKey, line, needsSave, save]);

  return { text, setText: setTyped, save, restore, justSaved };
}
