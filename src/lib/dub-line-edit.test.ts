import assert from "node:assert/strict";
import { test } from "node:test";
import { between, cuts, exactTime, parseTime } from "./dub-line-edit.ts";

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
  assert.deepEqual(between(5, 3), [3, 4, 5]);
});
