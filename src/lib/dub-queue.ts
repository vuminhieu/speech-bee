/** What the screen says about the queue of videos. */
import type { DubQueue, QueueItem, QueueProgress } from "./dub-queue-api.ts";
import { watchText } from "./dub-check.ts";
import { groupOf } from "./dub-state.ts";
import type { DubbingSummary } from "./dubbing-api.ts";
import { compareEpisodes } from "./video-names.ts";

const byName = new Intl.Collator("vi", { numeric: true, sensitivity: "base" });
const nameOf = (path: string) => path.split(/[\\/]/).pop() ?? path;

/** "Tập 2" comes before "Tập 10". The same file is only taken once. */
export const inOrder = (videos: string[]) => [...new Set(videos)].sort((a, b) => byName.compare(nameOf(a), nameOf(b)));

const STEPS = { listen: "Đang chép lời", translate: "Đang dịch", read: "Đang đọc", removeVoice: "Đang tách lời gốc", mix: "Đang trộn tiếng", write: "Đang ghi video" } as const;

export type QueueTone = "running" | "ready" | "done" | "failed" | "idle";

/** What is written beside a video, and how it is marked. */
export function itemState(item: QueueItem, queue: Pick<DubQueue, "current" | "active">, progress: QueueProgress | null): { text: string; tone: QueueTone } {
  if (item.leftOut !== null) return { text: item.leftOut, tone: "failed" };
  const isCurrent = queue.current === item.id;
  const own = isCurrent && progress?.id === item.id ? progress : null;
  if (item.waitsForReview) {
    if (isCurrent && own && own.step === null) return { text: `Chờ duyệt, đang đọc sẵn ${Math.floor(own.share * 100)}%`, tone: "ready" };
    // The step before is just being finished.
    return { text: "Chờ duyệt bản dịch", tone: "ready" };
  }
  // Some steps notice it only after a few seconds.
  if (isCurrent && !queue.active) return { text: "Đang dừng…", tone: "running" };
  if (isCurrent) return { text: own?.step ? `${STEPS[own.step]}, ${Math.floor(own.share * 100)}%` : "Đang chuẩn bị…", tone: "running" };
  if (item.exported && item.placesToWatch > 0) return { text: `Đã có video, ${watchText(item.placesToWatch)}`, tone: "ready" };
  if (item.exported) return { text: "Đã có video", tone: "done" };
  if (item.held) return { text: "Chờ bạn duyệt tập đầu", tone: "idle" };
  if (item.nextStep === "listen" || item.nextStep === "translate") return { text: "Chưa tới lượt", tone: "idle" };
  return { text: "Đã duyệt, chờ làm tiếp", tone: "idle" };
}

/** It can be opened to look at the translation. Not while its last step is still being finished. */
export const canOpen = (item: QueueItem, queue: Pick<DubQueue, "current">, progress: QueueProgress | null) =>
  item.leftOut === null &&
  (item.waitsForReview || item.exported) &&
  (queue.current !== item.id || (progress?.id === item.id && progress.step === null));

/** The next one the user can approve, after `id` in the list, or from its start. With a `film` only among its episodes, by their numbers. */
export function nextToReview(queue: DubQueue, id: string, film?: string): QueueItem | null {
  const items = film === undefined ? queue.items : queue.items.filter((item) => item.film?.id === film).sort((a, b) => compareEpisodes(a.film?.episode ?? "", b.film?.episode ?? ""));
  const at = items.findIndex((item) => item.id === id);
  const others = [...items.slice(at + 1), ...items.slice(0, Math.max(0, at))];
  return others.find((item) => item.waitsForReview && item.leftOut === null && item.id !== id) ?? null;
}

/** The translations that can be approved now: those of the queue in its order, then the others. */
export function toReview(queue: DubQueue, progress: QueueProgress | null, list: DubbingSummary[]): DubbingSummary[] {
  const queued = queue.items.filter((item) => item.waitsForReview && canOpen(item, queue, progress)).flatMap((item) => list.find(({ id }) => id === item.id) ?? []);
  return [...queued, ...list.filter((item) => groupOf(item) === "waiting" && !queue.items.some(({ id }) => id === item.id))];
}

/** Something is left that needs no decision of the user. */
export const hasWork = (queue: DubQueue) => queue.items.some((item) => item.leftOut === null && !item.waitsForReview && !item.held && !item.exported && item.nextStep !== null);

/** Finished part of everything, 0 to 1, or null when nothing runs. A video that waits for the approval counts with what was done. */
export function queueShare(queue: DubQueue, progress: QueueProgress | null): number | null {
  if (queue.current === null || !queue.active || !hasWork(queue)) return null;
  const counted = queue.items.filter((item) => item.leftOut === null);
  const own = progress?.id === queue.current && progress.step !== null ? progress.share : 0;
  const done = counted.filter((item) => item.waitsForReview || item.exported).length;
  return Math.min(1, (done + own) / counted.length);
}

export interface QueueGroup {
  /** Id of the film whose episodes these are. Null for a single video. */
  film: string | null;
  items: QueueItem[];
}

/** Episodes of one film are shown together, where the first of them is. */
export function grouped(items: QueueItem[]): QueueGroup[] {
  const groups: QueueGroup[] = [];
  for (const item of items) {
    const known = item.film && groups.find((group) => group.film === item.film?.id);
    if (known) known.items.push(item);
    else groups.push({ film: item.film?.id ?? null, items: [item] });
  }
  return groups;
}

/** All ids after the group at `index` moved one place up or down. Its episodes stay together. */
export function movedGroup(items: QueueItem[], index: number, by: -1 | 1): string[] {
  const groups = grouped(items);
  const to = index + by;
  if (groups[index] && groups[to]) [groups[index], groups[to]] = [groups[to], groups[index]];
  return groups.flatMap((group) => group.items.map(({ id }) => id));
}
