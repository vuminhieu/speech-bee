import assert from "node:assert/strict";
import { test } from "node:test";
import { cuts, exactTime, isTextFieldTarget, keysOf, movedTo, parseTime, placesOf, rangeShown } from "./dub-line-edit.ts";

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
  assert.deepEqual(placesOf(shown, shown.slice(1)), [undefined, 0, 1, 2]);
  // Its words were changed a moment ago.
  assert.deepEqual(placesOf(shown, [shown[0], line(1, "@b", "b"), shown[3]]), [0, 1, undefined, 2]);
});

test("of lines said at the same time none is taken for another", () => {
  // Subtitles of the user have no original words.
  const shown = [line(5, "", "Chào anh."), line(5, "", "Hello.")];
  assert.deepEqual(placesOf(shown, shown), [0, 1]);
  assert.deepEqual(placesOf(shown, [shown[0], line(5, "", "Hello!")]), [0, 1]);
  // Clicked twice, the second one is gone already: that is no reason to delete the first.
  assert.deepEqual(placesOf(shown, [shown[0]]), [0, undefined]);
  assert.deepEqual(placesOf(shown, [shown[1]]), [undefined, 0]);
  // Nothing tells them apart, and there are still two.
  const same = [line(0, "a"), line(0, "a")];
  assert.deepEqual(placesOf(same, same), [0, 1]);
});

test("a line keeps its key when others are deleted", () => {
  const lines = [line(0, "a"), line(5, "", "x"), line(5, "", "y"), line(9, "b")];
  assert.equal(new Set(keysOf(lines)).size, 4);
  assert.deepEqual(keysOf(lines.slice(1)), keysOf(lines).slice(1));
});

test("Shift only chooses lines that are shown", () => {
  assert.deepEqual(rangeShown([0, 1, 2, 3, 4], 1, 3), [1, 2, 3]);
  assert.deepEqual(rangeShown([0, 2, 5, 9], 2, 9), [2, 5, 9]);
  assert.deepEqual(rangeShown([0, 2, 5, 9], 9, 2), [2, 5, 9]);
  // The one it starts from was hidden since.
  assert.deepEqual(rangeShown([0, 5, 9], 2, 9), [5, 9]);
});

test("the line that is worked on stays the same when others go or come back", () => {
  const all = [0, 1, 2, 3, 4].map((start) => line(start, `${start}`));
  const some = [all[1], all[3], all[4]];
  assert.equal(movedTo(3, all, some), 1);
  assert.equal(movedTo(1, some, all), 3);
  // It was deleted itself: the next one takes its place, or the last one.
  assert.equal(movedTo(2, all, some), 1);
  assert.equal(movedTo(4, all, all.slice(0, 2)), 1);
});

test("isTextFieldTarget only matches text typing fields and ignores select/button controls", () => {
  assert.equal(isTextFieldTarget({ tagName: "TEXTAREA" }), true);
  assert.equal(isTextFieldTarget({ tagName: "textarea" }), true);
  assert.equal(isTextFieldTarget({ tagName: "INPUT", type: "text" }), true);
  assert.equal(isTextFieldTarget({ tagName: "INPUT" }), true);
  assert.equal(isTextFieldTarget({ tagName: "SELECT" }), false);
  assert.equal(isTextFieldTarget({ tagName: "select" }), false);
  assert.equal(isTextFieldTarget({ tagName: "BUTTON" }), false);
  assert.equal(isTextFieldTarget({ tagName: "INPUT", type: "checkbox" }), false);
  assert.equal(isTextFieldTarget({ tagName: "INPUT", type: "radio" }), false);
  assert.equal(isTextFieldTarget(null), false);
});
