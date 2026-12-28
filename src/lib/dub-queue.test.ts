import assert from "node:assert/strict";
import { test } from "node:test";
import { canOpen, grouped, hasWork, inOrder, itemState, movedGroup, nextToReview, queueShare, toReview } from "./dub-queue.ts";
import type { DubQueue, QueueItem } from "./dub-queue-api.ts";
import type { DubbingSummary } from "./dubbing-api.ts";

const item = (id: string, part: Partial<QueueItem> = {}): QueueItem => ({
  id, title: id, film: null, language: "chinese", nextStep: "listen", waitsForReview: false, held: false, exported: false, placesToWatch: 0, seconds: 60, picture: null, leftOut: null, ...part,
});
const waiting = { nextStep: "read", waitsForReview: true } as const;
const done = { nextStep: null, exported: true } as const;
const queue = (items: QueueItem[], part: Partial<DubQueue> = {}): DubQueue => ({ items, active: true, stopped: null, current: null, ...part });

test("episodes are sorted by their numbers", () => {
  assert.deepEqual(inOrder(["D:\\b\\Tập 10.mp4", "D:\\a\\Tập 2.mp4", "D:\\a\\tập 1.mkv", "D:\\a\\Tập 2.mp4"]), ["D:\\a\\tập 1.mkv", "D:\\a\\Tập 2.mp4", "D:\\b\\Tập 10.mp4"]);
});

test("every video says what happens with it", () => {
  const all = queue([item("a", waiting), item("b"), item("c", { held: true }), item("d", { leftOut: "Hỏng." }), item("e", done), item("f", { nextStep: "read" })], { current: "b" });
  const says = (id: string, progress = { id: "b", step: "translate", share: 0.419 } as Parameters<typeof itemState>[2]) => itemState(all.items.find((i) => i.id === id)!, all, progress);
  assert.deepEqual(["a", "b", "c", "d", "e", "f"].map((id) => says(id).tone), ["ready", "running", "idle", "failed", "done", "idle"]);
  assert.equal(says("b").text, "Đang dịch, 41%");
  // The progress of the one before must not be shown for this one.
  assert.equal(says("b", { id: "a", step: "translate", share: 0.9 }).text, "Đang chuẩn bị…");
  assert.equal(itemState(all.items[1], { current: "b", active: false }, null).text, "Đang dừng…");
  assert.match(itemState(all.items[0], { current: "a", active: true }, { id: "a", step: null, share: 0.5 }).text, /đọc sẵn 50%/);
});

test("a finished video says when it should be looked at", () => {
  const says = (part: Partial<QueueItem>) => itemState(item("a", part), queue([]), null);
  assert.deepEqual(says(done), { text: "Đã có video", tone: "done" });
  assert.deepEqual(says({ ...done, placesToWatch: 3 }), { text: "Đã có video, 3 chỗ nên xem lại", tone: "ready" });
});

test("a translation can be opened when its step is over", () => {
  const ready = item("a", waiting);
  assert.ok(canOpen(ready, { current: null }, null) && canOpen(ready, { current: "a" }, { id: "a", step: null, share: 0 }));
  assert.ok(!canOpen(ready, { current: "a" }, { id: "a", step: "translate", share: 1 }) && !canOpen(item("b"), { current: null }, null));
  assert.ok(!canOpen(item("c", { ...waiting, leftOut: "Hỏng." }), { current: null }, null));
});

test("after one approval comes the next video that waits", () => {
  const all = queue([item("a", waiting), item("b"), item("c", waiting), item("d", waiting)]);
  assert.equal(nextToReview(all, "c")?.id, "d");
  assert.equal(nextToReview(all, "d")?.id, "a");
  assert.equal(nextToReview(all, "gone")?.id, "a");
  assert.equal(nextToReview(queue([item("a", waiting)]), "a"), null);
});

test("the share counts whole videos and the running one", () => {
  const all = queue([item("a", waiting), item("b"), item("c"), item("d", { leftOut: "x" }), item("e", done)], { current: "b" });
  assert.equal(queueShare(all, { id: "b", step: "translate", share: 0.5 }), 2.5 / 4);
  assert.equal(queueShare({ ...all, current: null }, null), null);
  // Reading ahead is not work the user waits for.
  assert.equal(queueShare(queue([item("a", waiting)], { current: "a" }), { id: "a", step: null, share: 0.5 }), null);
  assert.ok(hasWork(all) && !hasWork(queue([item("a", waiting), item("c", { held: true }), item("e", done)])));
});

test("videos move one place", () => {
  const items = ["a", "b", "c"].map((id) => item(id));
  assert.deepEqual([movedGroup(items, 1, -1), movedGroup(items, 1, 1), movedGroup(items, 0, -1)], [["b", "a", "c"], ["a", "c", "b"], ["a", "b", "c"]]);
});

test("translations of the queue are approved first, each video once", () => {
  const listed = (id: string, waitsForReview = true) => ({ id, waitsForReview, exported: false, problem: null }) as DubbingSummary;
  const list = ["alone", "c", "busy", "a"].map((id) => listed(id)).concat(listed("open", false));
  const all = queue([item("a", waiting), item("busy", waiting), item("b"), item("c", waiting), item("gone", waiting)], { current: "busy" });
  // The last step of "busy" is still being finished.
  assert.deepEqual(toReview(all, { id: "busy", step: "translate", share: 1 }, list).map(({ id }) => id), ["a", "c", "alone"]);
  assert.deepEqual(toReview(queue([]), null, []), []);
});

const episode = (id: string, film: string, number: string, part: Partial<QueueItem> = {}) => item(id, { film: { id: film, name: `Phim ${film}`, episode: number }, ...part });

test("episodes of a film are one entry, where the first of them is", () => {
  const items = [item("a"), episode("b", "x", "1"), item("c"), episode("d", "y", "7"), episode("e", "x", "2")];
  assert.deepEqual(grouped(items).map(({ film, items }) => [film, ...items.map(({ id }) => id)]), [[null, "a"], ["x", "b", "e"], [null, "c"], ["y", "d"]]);
  assert.deepEqual(grouped([]), []);
});

test("a film moves past its neighbour with all its episodes", () => {
  const items = [item("a"), episode("b", "x", "1"), item("c"), episode("d", "y", "7"), episode("e", "x", "2")];
  assert.deepEqual(movedGroup(items, 1, 1), ["a", "c", "b", "e", "d"]);
  assert.deepEqual(movedGroup(items, 1, -1), ["b", "e", "a", "c", "d"]);
  assert.deepEqual(movedGroup(items, 3, -1), ["a", "b", "e", "d", "c"]);
  // At the ends nothing moves, and nothing is lost.
  assert.deepEqual([movedGroup(items, 0, -1), movedGroup(items, 3, 1)].map((ids) => [...ids].sort().join("")), ["abcde", "abcde"]);
  assert.deepEqual(movedGroup(items, 0, -1), ["a", "b", "e", "c", "d"]);
});

test("within a film the next episode by number comes after an approval", () => {
  const all = queue([episode("t10", "x", "10", waiting), item("alone", waiting), episode("t2", "x", "2", waiting), episode("other", "y", "3", waiting), episode("t3", "x", "3"), episode("t4", "x", "4", waiting)]);
  assert.equal(nextToReview(all, "t2", "x")?.id, "t4");
  assert.equal(nextToReview(all, "t4", "x")?.id, "t10");
  assert.equal(nextToReview(all, "t10", "x")?.id, "t2", "back to one that was left out");
  assert.equal(nextToReview(all, "other", "y"), null);
});
