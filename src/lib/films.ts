/** The episodes of a film, and what can be done with each. */
import { watchText } from "./dub-check.ts";
import type { DubQueue, QueueItem, QueueProgress } from "./dub-queue-api.ts";
import { canOpen, itemState } from "./dub-queue.ts";
import { stateOf } from "./dub-state.ts";
import type { DubbingSummary } from "./dubbing-api.ts";
import { compareEpisodes } from "./video-names.ts";

export type EpisodeState = "waiting" | "done" | "failed" | "running" | "queued" | "open" | "broken";
/** What is most likely to be done next. */
export type EpisodeAction = "review" | "open" | "retry" | "goOn";
export type EpisodeMenu = "first" | "leave" | "folder" | "number" | "trim" | "delete";

export interface EpisodeRow {
  id: string;
  episode: string;
  summary: DubbingSummary;
  state: EpisodeState;
  /** What is said about it. */
  text: string;
  /** Its video should be looked at. */
  warns: boolean;
  /** Finished part of its work, 0 to 1, while it is worked on. */
  share: number | null;
  /** Null when there is nothing to do, or not yet. */
  action: EpisodeAction | null;
  menu: EpisodeMenu[];
}

function stateIn(summary: DubbingSummary, item: QueueItem | undefined, current: string | null): EpisodeState {
  if (summary.problem !== null) return "broken";
  if (!item) return summary.exported ? "done" : summary.waitsForReview ? "waiting" : "open";
  if (item.leftOut !== null) return "failed";
  // It may be read ahead meanwhile, which changes nothing for the user.
  if (item.waitsForReview) return "waiting";
  if (item.id === current) return "running";
  return item.exported ? "done" : "queued";
}

const ACTIONS: Record<EpisodeState, EpisodeAction | null> = { waiting: "review", done: "open", failed: "retry", running: null, queued: null, open: "goOn", broken: null };

/** Those of this film, in the order of their numbers. */
export function episodesOfFilm(film: string, list: DubbingSummary[], queue: DubQueue, progress: QueueProgress | null): EpisodeRow[] {
  const items = new Map(queue.items.map((item) => [item.id, item]));
  const rows = list.flatMap((summary): EpisodeRow[] => {
    if (summary.film?.id !== film) return [];
    const item = items.get(summary.id);
    const state = stateIn(summary, item, queue.current);
    const warns = state === "done" && summary.placesToWatch > 0;
    const isBusy = item !== undefined && item.waitsForReview && !canOpen(item, queue, progress);
    const menu: EpisodeMenu[] = [];
    if (state === "queued") menu.push("first");
    if (item && state !== "done" && state !== "broken") menu.push("leave");
    if (state === "done") menu.push("folder");
    if (state !== "running" && state !== "broken") menu.push("number");
    if (state === "done" && summary.freeable > 0) menu.push("trim");
    if (state !== "running") menu.push("delete");
    return [
      {
        id: summary.id,
        episode: summary.film.episode,
        summary,
        state,
        text: state === "done" ? ["Đã xong", warns && watchText(summary.placesToWatch), summary.trimmed && "đã dọn tệp nặng"].filter(Boolean).join(", ") : item && state !== "broken" ? itemState(item, queue, progress).text.replace(/ bản dịch$/, "") : stateOf(summary).replace(/ bản dịch$/, ""),
        warns,
        share: state === "running" && progress?.id === summary.id && progress.step !== null ? progress.share : null,
        action: isBusy ? null : ACTIONS[state],
        menu,
      },
    ];
  });
  return rows.sort((a, b) => compareEpisodes(a.episode, b.episode));
}

export type EpisodeGroup = "waiting" | "doing" | "done";
export const groupOfEpisode = ({ state }: EpisodeRow): EpisodeGroup => (state === "waiting" || state === "done" ? state : "doing");

export function countsOf(rows: EpisodeRow[]): Record<EpisodeGroup | "all", number> {
  const counts = { all: rows.length, waiting: 0, doing: 0, done: 0 };
  for (const row of rows) counts[groupOfEpisode(row)]++;
  return counts;
}

const SAID: [EpisodeState[], string][] = [
  [["done"], "đã xong"],
  [["waiting"], "chờ duyệt"],
  [["running"], "đang làm"],
  [["queued"], "chưa tới lượt"],
  [["open"], "đang dở"],
  [["failed", "broken"], "bị lỗi"],
];

/** "12 tập: 3 đã xong, 3 chờ duyệt" */
export function describeCounts(rows: EpisodeRow[]): string {
  if (rows.length === 0) return "Chưa có tập nào";
  const parts = SAID.map(([states, name]) => [rows.filter((row) => states.includes(row.state)).length, name] as const);
  return `${rows.length} tập: ${parts.filter(([count]) => count > 0).map(([count, name]) => `${count} ${name}`).join(", ")}`;
}

/** The first translation that can be approved now, after the episode `after` or from the start. */
export function nextWaiting(rows: EpisodeRow[], after?: string): EpisodeRow | null {
  const at = rows.findIndex((row) => row.id === after);
  return [...rows.slice(at + 1), ...rows.slice(0, Math.max(0, at))].find((row) => row.action === "review") ?? null;
}

/** More would be too narrow to tell apart. */
const MOST_SINGLE = 40;

/** Parts of the bar that shows how far a film is. */
export function segmentsOf(rows: EpisodeRow[]): { state: EpisodeState; size: number }[] {
  if (rows.length <= MOST_SINGLE) return rows.map(({ state }) => ({ state, size: 1 }));
  return SAID.flatMap(([states]) => states).flatMap((state) => {
    const size = rows.filter((row) => row.state === state).length;
    return size > 0 ? [{ state, size }] : [];
  });
}
