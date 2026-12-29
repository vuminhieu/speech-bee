import assert from "node:assert/strict";
import { test } from "node:test";
import { describeReading } from "./dub-emotions.ts";

test("only what differs from the video is written below a line", () => {
  assert.equal(describeReading(null, "usual"), null);
  assert.equal(describeReading("Mai Anh", "usual"), "Giọng: Mai Anh");
  assert.equal(describeReading(null, "angry"), "Cảm xúc: Giận");
  assert.equal(describeReading("Mai Anh", "sad"), "Giọng: Mai Anh · Cảm xúc: Buồn");
});
