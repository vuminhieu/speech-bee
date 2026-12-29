import { useCallback, useEffect, useRef } from "react";
import { toast } from "sonner";
import type { DubbingState } from "@/hooks/use-dubbing";
import { placesOf } from "@/lib/dub-line-edit";
import type { DubLine } from "@/lib/dubbing-api";

/**
 * Deletes lines of the dubbing `id` and offers to undo it. Both functions take the list the lines were chosen from and
 * their numbers there. `onMoved` is told how the lines were and are now; it must stay the same.
 */
export function useLineRemoval(id: string, { moveLines, running }: Pick<DubbingState, "moveLines" | "running">, onMoved: (before: DubLine[], now: DubLine[]) => void) {
  /** The messages that can undo a deletion. */
  const undos = useRef<(string | number)[]>([]);
  // Nothing can be undone from another screen or while the video is made. The lines are still among the deleted ones.
  const working = running !== null;
  const isWorking = useRef(working);
  useEffect(() => {
    isWorking.current = working;
    return () => undos.current.splice(0).forEach((message) => toast.dismiss(message));
  }, [working]);

  const restore = useCallback(
    async (shown: DubLine[], wanted: number[]) => {
      const done = await moveLines(id, "restore", shown, wanted);
      if (done) onMoved(done.before, done.now.lines);
    },
    [moveLines, id, onMoved],
  );
  const remove = useCallback(
    async (shown: DubLine[], wanted: number[]) => {
      const done = await moveLines(id, "remove", shown, wanted);
      if (!done) return;
      const { moved, before, now } = done;
      onMoved(before, now.lines);
      const undo = () => void restore(now.removed, placesOf(moved, now.removed).flatMap((place) => place ?? []));
      // The work may have been started while this was saved.
      const action = isWorking.current ? undefined : { label: "Hoàn tác", onClick: undo };
      undos.current.push(toast(`Đã xóa ${moved.length.toLocaleString("vi-VN")} câu`, { duration: 12_000, action }));
    },
    [moveLines, id, onMoved, restore],
  );
  return { remove, restore };
}
