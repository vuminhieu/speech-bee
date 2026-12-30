import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import type { DubbingState } from "@/hooks/use-dubbing";
import { type DoneReplace, lineTextOf, remapSwaps, type SwapRecord, undoSwaps } from "@/lib/dub-find";
import type { Dubbing, DubLine, TextSwap } from "@/lib/dubbing-api";

const count = (n: number) => n.toLocaleString("vi-VN");

export interface ApplyResult {
  ok: boolean;
  appliedLines: number;
  skipped: number;
  now?: Dubbing;
}

/**
 * Holds the latest Find-and-Replace undo history for one open dubbing.
 * Mounted in `DubEditor` so undo stays available after closing the replace panel or exporting.
 */
export function useTextReplace(id: string, { swapTexts, running }: Pick<DubbingState, "swapTexts" | "running">) {
  const [last, setLast] = useState<DoneReplace | null>(null);
  const [busy, setBusy] = useState(false);
  const undos = useRef<(string | number)[]>([]);
  const working = running !== null;
  const isWorking = useRef(working);

  useEffect(() => {
    isWorking.current = working;
    return () => undos.current.splice(0).forEach((message) => toast.dismiss(message));
  }, [working]);

  const undo = useCallback(
    async (target?: DoneReplace) => {
      if (isWorking.current) return;
      const done = target ?? last;
      if (!done) return;
      setBusy(true);
      undos.current.splice(0).forEach((message) => toast.dismiss(message));
      const result = await swapTexts(id, (newest) => undoSwaps(done, newest));
      setBusy(false);
      if (!result) return;

      const undone = result.swaps.length - result.skipped.length;
      const skipped = result.gone + result.skipped.length;
      // Keep undo history when nothing could be reverted (e.g. a temporary voice-change mismatch).
      if (undone > 0) setLast((current) => (current === done ? null : current));

      if (undone > 0 && skipped === 0) {
        toast.success(`Đã hoàn tác ${count(undone)} câu`);
      } else if (undone > 0) {
        toast(`Đã hoàn tác ${count(undone)} câu (bỏ qua ${count(skipped)} câu đã sửa thêm hoặc đã xóa)`);
      } else {
        toast(`Chưa hoàn tác được câu nào (bỏ qua ${count(skipped)} câu đã sửa thêm hoặc đã xóa)`);
      }
    },
    [id, last, swapTexts],
  );

  const apply = useCallback(
    async (shownLines: readonly DubLine[], swaps: readonly TextSwap[], hitCount: number): Promise<ApplyResult> => {
      if (swaps.length === 0) return { ok: true, appliedLines: 0, skipped: 0 };
      setBusy(true);
      const result = await swapTexts(id, (newest) => remapSwaps(shownLines, swaps, newest));
      setBusy(false);
      if (!result) return { ok: false, appliedLines: 0, skipped: 0 };

      const skippedSet = new Set(result.skipped);
      const records: SwapRecord[] = [];
      for (const swap of result.swaps) {
        if (skippedSet.has(swap.index)) continue;
        const afterLine = result.now.lines[swap.index];
        if (!afterLine) continue;
        records.push({
          index: swap.index,
          start: afterLine.start,
          end: afterLine.end,
          before: swap.expected,
          after: lineTextOf(afterLine),
        });
      }
      const totalSkipped = result.gone + result.skipped.length;

      if (records.length > 0) {
        const done: DoneReplace = { lines: result.now.lines, records };
        setLast(done);
        undos.current.splice(0).forEach((message) => toast.dismiss(message));
        const action = isWorking.current ? undefined : { label: "Hoàn tác", onClick: () => void undo(done) };
        const message =
          totalSkipped === 0
            ? `Đã thay ${count(hitCount)} chỗ trong ${count(records.length)} câu`
            : `Đã thay trong ${count(records.length)} câu (bỏ qua ${count(totalSkipped)} câu vừa thay đổi)`;
        undos.current.push(toast.success(message, { duration: 12_000, action }));
      } else if (totalSkipped > 0) {
        toast(`Bỏ qua ${count(totalSkipped)} câu vừa thay đổi, chưa có câu nào bị sửa`);
      }

      return { ok: true, appliedLines: records.length, skipped: totalSkipped, now: result.now };
    },
    [id, swapTexts, undo],
  );

  return {
    canUndo: last !== null,
    busy,
    working,
    apply,
    undo: () => void undo(),
  };
}

export type TextReplaceState = ReturnType<typeof useTextReplace>;
