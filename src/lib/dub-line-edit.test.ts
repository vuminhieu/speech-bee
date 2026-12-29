import assert from "node:assert/strict";
import { test } from "node:test";
import { cuts, exactTime, indexAfterRemoval, indicesOf, parseTime, rangeShown } from "./dub-line-edit.ts";

test("a line can be cut after each word", () => {
  assert.deepEqual(cuts("Chào  anh. Đi 😀 đâu"), [
    { word: "Chào", at: 6 },
    { word: "anh.", at: 11 },
    { word: "Đi", at: 14 },
    { word: "😀", at: 16 },
    { word: "đâu", at: 19 },
  ]);
  assert.deepEqual(cuts("  "), []);
});

test("times are written and read the same way", () => {
  assert.deepEqual([62.34, 0, 59.96, 3725.5].map(exactTime), ["1:02,3", "0:00,0", "1:00,0", "1:02:05,5"]);
  assert.deepEqual(["1:02,3", " 62.5 ", "1:00:05", "7"].map(parseTime), [62.3, 62.5, 3605, 7]);
  assert.deepEqual(["", "a", "1:", "1:2:3:4", "-3", "1.5:03"].map(parseTime), [null, null, null, null, null, null]);
});

const line = (start: number, en: string, vi = "") => ({ start, end: start + 1, en, vi });

test("lines are found by what they are, because their numbers change", () => {
  const shown = [line(0, "TikTok"), line(1, "@a"), line(2, "Hello."), line(3, "Bye.")];
  // The first one was deleted, and the answer is not on the screen yet.
  const newest = shown.slice(1);
  assert.deepEqual(indicesOf(newest, [shown[1]]), [0]);
  // Gone already.
  assert.deepEqual(indicesOf(newest, [shown[0]]), []);
  assert.deepEqual(indicesOf(newest, [shown[3], shown[1]]), [0, 2]);
});

test("a line is still found when its words were just changed", () => {
  const newest = [line(0, "Hi.", "Chào"), line(1, "Bye!", "Tạm biệt nhé")];
  assert.deepEqual(indicesOf(newest, [line(1, "Bye.", "Tạm biệt")]), [1]);
});

test("of lines said at the same time the one with the same words is meant", () => {
  const newest = [line(0, "a"), line(0, "b"), line(0, "c")];
  assert.deepEqual(indicesOf(newest, [line(0, "b")]), [1]);
  // Each stands for one line, whichever is asked for first.
  assert.deepEqual(indicesOf(newest, [line(0, "x"), line(0, "a")]), [0, 1]);
  assert.deepEqual(indicesOf([line(0, "a"), line(0, "a")], [line(0, "a"), line(0, "a")]), [0, 1]);
});

test("Shift only chooses lines that are shown", () => {
  assert.deepEqual(rangeShown([0, 1, 2, 3, 4], 1, 3), [1, 2, 3]);
  assert.deepEqual(rangeShown([0, 2, 5, 9], 2, 9), [2, 5, 9]);
  assert.deepEqual(rangeShown([0, 2, 5, 9], 9, 2), [2, 5, 9]);
  // The one it starts from was hidden since.
  assert.deepEqual(rangeShown([0, 5, 9], 2, 9), [5, 9]);
});

test("the line that is worked on stays the same when others are deleted", () => {
  assert.equal(indexAfterRemoval(7, [0, 1, 2, 27]), 4);
  assert.equal(indexAfterRemoval(1, [4]), 1);
  // It was deleted itself: the next one takes its place.
  assert.equal(indexAfterRemoval(3, [1, 3]), 2);
});
