import assert from "node:assert/strict";
import test from "node:test";
import type { DubQueue, QueueItem } from "./dub-queue-api.ts";
import type { DubbingSummary } from "./dubbing-api.ts";
import { countsOf, describeCounts, episodesOfFilm, type EpisodeState, nextWaiting, segmentsOf } from "./films.ts";

const of = (id: string, episode: string) => ({ id, name: "Đường Về", episode });
const saved = (episode: string, part: Partial<DubbingSummary> = {}): DubbingSummary => ({
  id: `t${episode}`, video: `${episode}.mp4`, title: `Đường Về - Tập ${episode}`, film: of("a", episode), nextStep: "listen", waitsForReview: false, exported: false, placesToWatch: 0, trimmed: false,
  bytes: 0, freeable: 0, lines: 10, translated: 0, seconds: 60, picture: null, problem: null, ...part,
});
const queued = (episode: string, part: Partial<QueueItem> = {}): QueueItem => ({
  id: `t${episode}`, title: "", film: of("a", episode), language: "english", nextStep: "listen", waitsForReview: false, held: false, exported: false, seconds: 60, picture: null, leftOut: null, ...part,
});
const queue = (items: QueueItem[], current: string | null = null): DubQueue => ({ items, active: true, stopped: null, current });
const rows = (list: DubbingSummary[], items: QueueItem[] = [], current: string | null = null) => episodesOfFilm("a", list, queue(items, current), null);

test("each episode is there once, in the order of the numbers", () => {
  const list = ["10", "8", "7-8", "2", "7.5", "7"].map((episode) => saved(episode));
  list.push(saved("1", { film: of("b", "1") }), saved("3", { film: null }));
  assert.deepEqual(rows(list, [queued("2"), queued("10")]).map((row) => row.episode), ["2", "7", "7-8", "7.5", "8", "10"]);
});

test("the queue knows better how far an episode is", () => {
  const list = [saved("1", { nextStep: "translate" })];
  assert.equal(rows(list)[0].state, "open");
  assert.equal(rows(list, [queued("1", { waitsForReview: true })])[0].state, "waiting");
  assert.equal(rows(list, [queued("1")], "t1")[0].state, "running");
});

test("each state has one thing to do next", () => {
  const kinds: [EpisodeState, ReturnType<typeof rows>[number]][] = [
    ["waiting", rows([saved("1", { waitsForReview: true })])[0]],
    ["waiting", rows([saved("1")], [queued("1", { waitsForReview: true })])[0]],
    ["done", rows([saved("1", { exported: true, freeable: 5 })])[0]],
    ["done", rows([saved("1", { freeable: 5 })], [queued("1", { exported: true })])[0]],
    ["failed", rows([saved("1")], [queued("1", { leftOut: "hỏng" })])[0]],
    ["queued", rows([saved("1")], [queued("1")])[0]],
    ["running", rows([saved("1")], [queued("1")], "t1")[0]],
    ["open", rows([saved("1")])[0]],
    ["broken", rows([saved("1", { problem: "tệp hỏng" })])[0]],
  ];
  assert.deepEqual(kinds.map(([, row]) => row.state), kinds.map(([state]) => state));
  const next = kinds.map(([state, row]) => `${state}: ${row.action ?? "-"}, ${row.menu.join(" ")}`);
  assert.deepEqual([...new Set(next)], [
    "waiting: review, number delete",
    "waiting: review, leave number delete",
    "done: open, folder number trim delete",
    "failed: retry, leave number delete",
    "queued: -, first leave number delete",
    "running: -, leave",
    "open: goOn, number delete",
    "broken: -, delete",
  ]);
  // Its last step is still being finished.
  assert.equal(rows([saved("1")], [queued("1", { waitsForReview: true })], "t1")[0].action, null);
});

test("what is told about all of them adds up", () => {
  const all = rows([saved("1", { exported: true }), saved("2", { waitsForReview: true }), saved("3"), saved("4"), saved("5"), saved("6")], [queued("3"), queued("4"), queued("5", { leftOut: "hỏng" })], "t3");
  assert.deepEqual(countsOf(all), { all: 6, waiting: 1, doing: 4, done: 1 });
  assert.equal(describeCounts(all), "6 tập: 1 đã xong, 1 chờ duyệt, 1 đang làm, 1 chưa tới lượt, 1 đang dở, 1 bị lỗi");
  assert.equal(describeCounts(rows([])), "Chưa có tập nào");
  assert.equal(nextWaiting(all)?.episode, "2");
  assert.equal(nextWaiting(rows([saved("1")])), null);
});

test("a long film is shown in parts instead of single episodes", () => {
  const list = Array.from({ length: 60 }, (_, i) => saved(`${i + 1}`, i < 45 ? { exported: true } : {}));
  assert.deepEqual(segmentsOf(rows(list)), [{ state: "done", size: 45 }, { state: "open", size: 15 }]);
  assert.deepEqual(segmentsOf(rows(list.slice(43, 47))).map(({ state, size }) => `${state}${size}`), ["done1", "done1", "open1", "open1"]);
});

test("an episode whose video should be looked at stands out", () => {
  const [fine, odd] = episodesOfFilm("a", [saved("1", { exported: true }), saved("2", { exported: true, placesToWatch: 2, trimmed: true })], { items: [], active: false, stopped: null, current: null }, null);
  assert.deepEqual([fine.warns, fine.text], [false, "Đã xong"]);
  assert.deepEqual([odd.warns, odd.state, odd.text], [true, "done", "Đã xong, 2 chỗ nên xem lại, đã dọn tệp nặng"]);
});
