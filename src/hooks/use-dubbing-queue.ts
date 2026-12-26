import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import {
  addToDubbingQueue,
  dubbingQueue,
  type DubQueue,
  type ForFilm,
  type NewVideo,
  onDubbingQueue,
  onQueueProgress,
  orderDubbingQueue,
  pauseDubbingQueue,
  type QueueProgress,
  removeFromDubbingQueue,
  retryInDubbingQueue,
  startDubbingQueue,
} from "@/lib/dub-queue-api";
import { movedGroup } from "@/lib/dub-queue";
import type { DubbingLanguage, DubbingSettings, SubtitleSource } from "@/lib/dubbing-api";
import { errorMessage, fileName } from "@/lib/format";

const EMPTY: DubQueue = { items: [], active: false, stopped: null, current: null };

/** The queue of videos. The app works through it whether this screen is shown or not. `onDone`: a video left it or was finished. */
export function useDubbingQueue(onDone: () => void) {
  const [queue, setQueue] = useState(EMPTY);
  const [progress, setProgress] = useState<QueueProgress | null>(null);
  const [adding, setAdding] = useState(false);
  const told = useRef(onDone);
  told.current = onDone;
  const known = useRef("");

  const show = useCallback((next: DubQueue) => {
    setQueue(next);
    const finished = next.items.map((item) => `${item.id}${item.exported}`).join();
    if (finished !== known.current) told.current();
    known.current = finished;
  }, []);

  useEffect(() => {
    let left = false;
    const stops = [onDubbingQueue((next) => !left && show(next)), onQueueProgress((next) => !left && setProgress(next))];
    // After listening began, so that nothing is missed in between.
    void Promise.all(stops).then(dubbingQueue).then((first) => !left && show(first), () => {});
    return () => {
      left = true;
      for (const stop of stops) void stop.then((end) => end());
    };
  }, [show]);

  const tell = (work: Promise<unknown>) => void work.catch((e) => toast.error(errorMessage(e)));

  return {
    queue,
    progress,
    adding,
    /** Resolves to the ids of those that were added. */
    add: async (videos: NewVideo[], film: ForFilm | null, language: DubbingLanguage, settings: DubbingSettings, stopForReview: boolean, afterFirst: boolean, subtitles: SubtitleSource | null) => {
      setAdding(true);
      try {
        const { ids, refused, lacksSpace } = await addToDubbingQueue(videos, film, language, settings, stopForReview, afterFirst, subtitles);
        if (ids.length > 0) toast.success(ids.length === 1 ? "Đã thêm 1 video vào hàng đợi" : `Đã thêm ${ids.length} video vào hàng đợi`);
        for (const { video, reason } of refused) toast.error(`${fileName(video)}: ${reason}`, { duration: 15_000 });
        if (lacksSpace) toast.warning(`Có thể không đủ chỗ cho cả hàng đợi. ${lacksSpace}`, { duration: 20_000 });
        return ids;
      } catch (e) {
        toast.error(errorMessage(e));
        return [];
      } finally {
        setAdding(false);
      }
    },
    start: () => tell(startDubbingQueue()),
    pause: () => tell(pauseDubbingQueue()),
    /** `index` counts a film as one. */
    move: (index: number, by: -1 | 1) => tell(orderDubbingQueue(movedGroup(queue.items, index, by))),
    remove: (...ids: string[]) => tell(Promise.all(ids.map(removeFromDubbingQueue))),
    /** Those that have their video. They stay among the recent ones. */
    clearDone: () => tell(Promise.all(queue.items.filter((item) => item.exported).map((item) => removeFromDubbingQueue(item.id)))),
    retry: (id: string) => tell(retryInDubbingQueue(id)),
  };
}

export type DubbingQueueState = ReturnType<typeof useDubbingQueue>;
