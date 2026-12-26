import { useState } from "react";
import { toast } from "sonner";
import type { DubbingState } from "@/hooks/use-dubbing";
import { stopPlayback } from "@/lib/playback";
import { nextToReview } from "@/lib/dub-queue";
import { countWithoutNames, dubbingQueue, type DubQueue, shareNames, startDubbingQueue, type WithoutNames } from "@/lib/dub-queue-api";
import { approveDubbing } from "@/lib/dubbing-api";
import { errorMessage } from "@/lib/format";

interface Approved {
  id: string;
  title: string;
  /** Id of the film it is an episode of. */
  film: string | null;
}

/** Approves a video of the queue: the queue makes the rest, and the user goes on with the next translation. Within a film
 * that opens by itself; after the last one `onFilm` shows the film. */
export function useQueueApproval(dubbing: DubbingState, queue: DubQueue, onFilm: (id: string) => void) {
  const [asked, setAsked] = useState<(Approved & { count: WithoutNames }) | null>(null);
  const [busy, setBusy] = useState(false);

  const finish = async ({ id, title, film }: Approved, share: boolean) => {
    setAsked(null);
    setBusy(true);
    try {
      if (share) await shareNames(id);
      await approveDubbing(id);
      // Names that were shared may have sent others back to the translation.
      const now = await dubbingQueue().catch(() => queue);
      const next = nextToReview(now, id, film ?? undefined);
      if (film !== null && next) {
        stopPlayback();
        await dubbing.open(next.id);
        void dubbing.reload();
      } else await dubbing.close();
      if (film !== null) onFilm(film);
      // A queue the user stopped only goes on when they say so: it would take the graphics card for all the others too.
      if (!now.active)
        toast.success(`Đã duyệt “${title}”. Hàng đợi đang dừng.`, { duration: 12_000, action: { label: "Chạy tiếp", onClick: () => void startDubbingQueue() } });
      else
        toast.success(`Đã duyệt “${title}”. Hàng đợi sẽ làm nốt video này.`, {
          duration: 12_000,
          action: next && film === null ? { label: `Mở ${next.title}`, onClick: () => void dubbing.open(next.id) } : undefined,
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
    approve: async (approved: Approved) => {
      if (busy) return;
      // What is still being typed belongs to it.
      if (!(await dubbing.allSaved())) return;
      const count = await countWithoutNames(approved.id).catch(() => ({ videos: 0, later: false }));
      if (count.videos > 0 || count.later) setAsked({ ...approved, count });
      else await finish(approved, false);
    },
    answer: (share: boolean) => asked && void finish(asked, share),
    close: () => setAsked(null),
  };
}
