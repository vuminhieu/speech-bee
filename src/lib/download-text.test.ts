import assert from "node:assert/strict";
import { test } from "node:test";
import { overallShare, quality, secondsLeft } from "./download-text.ts";

test("videos of any shape are named after their usual size", () => {
  const sizes: [number | null, number | null][] = [[1920, 1080], [1080, 1920], [1280, 720], [1920, 800], [1080, 1080], [640, 360], [null, 720]];
  assert.deepEqual(sizes.map(([width, height]) => quality({ width, height })), ["1080p", "1080p", "720p", "1080p", "1080p", "360p", null]);
});

test("the time left needs a size and a speed", () => {
  assert.equal(secondsLeft({ bytes: 40, total: 100, speed: 20 }), 3);
  assert.equal(secondsLeft({ bytes: 40, total: null, speed: 20 }), null);
  assert.equal(secondsLeft({ bytes: 0, total: 100, speed: null }), null);
});

test("the overall share does not fall back when one of the videos is finished", () => {
  assert.equal(overallShare([], 3), null);
  assert.equal(overallShare([1, 0.5], 0), overallShare([0.5], 1));
});
