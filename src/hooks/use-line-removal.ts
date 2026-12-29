import { useCallback, useEffect, useRef } from "react";
import { toast } from "sonner";
import type { DubbingState } from "@/hooks/use-dubbing";
import type { DubLine } from "@/lib/dubbing-api";

/** Deletes lines of the dubbing `id` and offers to undo it. `onMoved` must stay the same; it gets the numbers of the lines that were deleted, or none when some came back. */
export function useLineRemoval(id: string, { moveLines, running }: Pick<DubbingState, "moveLines" | "running">, onMoved: (removed: number[]) => void) {
  /** The messages that can undo a deletion. */
  const undos = useRef<(string | number)[]>([]);
  // Nothing can be undone from another screen or while the video is made. The lines are still among the deleted ones.
  const working = running !== null;
  useEffect(() => () => undos.current.splice(0).forEach((message) => toast.dismiss(message)), [working]);

  const restore = useCallback(
    async (wanted: DubLine[]) => {
      if ((await moveLines(id, "restore", wanted)).length > 0) onMoved([]);
    },
    [moveLines, id, onMoved],
  );
  const remove = useCallback(
    async (wanted: DubLine[]) => {
      const removed = await moveLines(id, "remove", wanted);
      if (removed.length === 0) return;
      onMoved(removed);
      undos.current.push(toast(`Đã xóa ${removed.length.toLocaleString("vi-VN")} câu`, { duration: 12_000, action: { label: "Hoàn tác", onClick: () => void restore(wanted) } }));
    },
    [moveLines, id, onMoved, restore],
  );
  return { remove, restore };
}
