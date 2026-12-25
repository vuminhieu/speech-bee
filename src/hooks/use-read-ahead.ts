import { useEffect, useState } from "react";
import { canReadAhead } from "@/lib/dub-state";
import { type Dubbing, type ReadAhead, readDubbingAhead } from "@/lib/dubbing-api";

/** How long nothing may change before reading starts. Whoever corrects one line mostly corrects another one soon. */
const QUIET_MS = 3000;

/**
 * Has the translation read while it waits for the user, so that little is left to do after the approval. Returns how
 * far that is, or null when there is nothing to tell. `idle`: nothing else is done with the dubbing.
 */
export function useReadAhead(project: Dubbing | null, idle: boolean): ReadAhead | null {
  const [progress, setProgress] = useState<(ReadAhead & { id: string }) | null>(null);
  const wanted = idle && project !== null && canReadAhead(project) ? project : null;

  // Every saved change makes another project. Reading then starts over, and finds what it read before.
  useEffect(() => {
    if (!wanted) return;
    const { id } = wanted;
    let left = false;
    const show = ({ done, total }: ReadAhead) => {
      if (left) return;
      // It runs through the lines it knows in a moment, which would only flicker.
      setProgress((before) => ({ id, total, done: before?.id === id && before.total === total ? Math.max(before.done, done) : done }));
    };
    // Only saves time later: a failure is told when the lines are really read.
    const timer = setTimeout(() => void readDubbingAhead(id, show).catch(() => {}), QUIET_MS);
    return () => {
      left = true;
      clearTimeout(timer);
    };
  }, [wanted]);

  return wanted && progress?.id === wanted.id ? progress : null;
}
