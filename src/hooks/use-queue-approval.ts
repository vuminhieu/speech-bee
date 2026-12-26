import { useState } from "react";
import { toast } from "sonner";
import type { DubbingState } from "@/hooks/use-dubbing";
import { nextToReview } from "@/lib/dub-queue";
import { countWithoutNames, dubbingQueue, type DubQueue, shareNames, startDubbingQueue, type WithoutNames } from "@/lib/dub-queue-api";
import { approveDubbing } from "@/lib/dubbing-api";
import { errorMessage } from "@/lib/format";

/** Approves a video of the queue: the queue makes the rest, and the user goes on with the next translation. */
export function useQueueApproval(dubbing: DubbingState, queue: DubQueue) {
  const [asked, setAsked] = useState<{ id: string; title: string; count: WithoutNames } | null>(null);
  const [busy, setBusy] = useState(false);

  const finish = async (id: string, title: string, share: boolean) => {
    setAsked(null);
    setBusy(true);
    try {
      if (share) await shareNames(id);
      await approveDubbing(id);
      // Names that were shared may have sent others back to the translation.
      const now = await dubbingQueue().catch(() => queue);
      const next = nextToReview(now, id);
      await dubbing.close();
      // A queue the user stopped only goes on when they say so: it would take the graphics card for all the others too.
      if (!now.active)
        toast.success(`Đã duyệt “${title}”. Hàng đợi đang dừng.`, { duration: 12_000, action: { label: "Chạy tiếp", onClick: () => void startDubbingQueue() } });
      else
        toast.success(`Đã duyệt “${title}”. Hàng đợi sẽ làm nốt video này.`, {
          duration: 12_000,
          action: next ? { label: `Mở ${next.title}`, onClick: () => void dubbing.open(next.id) } : undefined,
        });
    } catch (e) {
      toast.error(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };

  return {
    asked: asked?.count ?? null,
    busy,
    approve: async (id: string, title: string) => {
      if (busy) return;
      // What is still being typed belongs to it.
      if (!(await dubbing.allSaved())) return;
      const count = await countWithoutNames(id).catch(() => ({ videos: 0, later: false }));
      if (count.videos > 0 || count.later) setAsked({ id, title, count });
      else await finish(id, title, false);
    },
    answer: (share: boolean) => asked && void finish(asked.id, asked.title, share),
    close: () => setAsked(null),
  };
}
