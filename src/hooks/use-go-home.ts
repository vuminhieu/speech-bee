import { useEffect, useRef } from "react";

/** Calls `goHome` when the user presses the button of a screen that is already shown. `presses` counts how often that happened. */
export function useGoHome(presses: number, goHome: () => void) {
  const newest = useRef(goHome);
  useEffect(() => void (newest.current = goHome));
  const seen = useRef(presses);
  useEffect(() => {
    if (seen.current === presses) return;
    seen.current = presses;
    newest.current();
  }, [presses]);
}
