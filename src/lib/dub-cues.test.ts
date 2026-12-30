import assert from "node:assert/strict";
import { test } from "node:test";
import { type Cue, cueAt, cueTimeForFrame, shouldSyncCueOnTimeUpdate } from "./dub-cues.ts";

const SAMPLE: Cue[] = [
  { start: 1.0, end: 3.0, text: "Câu đầu tiên." },
  { start: 3.0, end: 5.5, text: "Câu thứ hai,\ncó hai dòng." },
  { start: 8.0, end: 10.0, text: "Câu sau khoảng lặng." },
];

test("cueAt returns null for empty list or non-finite time", () => {
  assert.equal(cueAt([], 0), null);
  assert.equal(cueAt([], 5), null);
  assert.equal(cueAt(SAMPLE, Number.NaN), null);
  assert.equal(cueAt(SAMPLE, Number.POSITIVE_INFINITY), null);
  assert.equal(cueAt(SAMPLE, Number.NEGATIVE_INFINITY), null);
});

test("cueAt respects [start, end) boundaries and gaps", () => {
  assert.equal(cueAt(SAMPLE, -1), null);
  assert.equal(cueAt(SAMPLE, 0), null);
  assert.equal(cueAt(SAMPLE, 0.998), null);

  assert.equal(cueAt(SAMPLE, 1.0), SAMPLE[0]);
  assert.equal(cueAt(SAMPLE, 2.5), SAMPLE[0]);
  assert.equal(cueAt(SAMPLE, 2.998), SAMPLE[0]);
  assert.equal(cueAt(SAMPLE, 3.0), SAMPLE[1]);
  assert.equal(cueAt(SAMPLE, 4.2), SAMPLE[1]);

  assert.equal(cueAt(SAMPLE, 5.5), null);
  assert.equal(cueAt(SAMPLE, 6.75), null);
  assert.equal(cueAt(SAMPLE, 7.998), null);

  assert.equal(cueAt(SAMPLE, 8.0), SAMPLE[2]);
  assert.equal(cueAt(SAMPLE, 9.998), SAMPLE[2]);
  assert.equal(cueAt(SAMPLE, 10.0), null);
  assert.equal(cueAt(SAMPLE, 20.0), null);
});

test("cueAt tolerates browser microsecond truncation at cue start", () => {
  const cues: Cue[] = [
    { start: 0.2, end: 1.007, text: "Câu trước." },
    { start: 1.007, end: 2.5, text: "Câu đích." },
    { start: 5.123, end: 7.0, text: "Câu sau khoảng lặng." },
  ];
  assert.equal(cueAt(cues, 1.006999), cues[1]);
  assert.equal(cueAt(cues, 5.122999), cues[2]);
  // Still before the cue when outside the 1ms tolerance.
  assert.equal(cueAt(cues, 5.121), null);
});

test("cueAt ignores blank text and zero-duration cues", () => {
  const cues: Cue[] = [
    { start: 0, end: 0, text: "Không có thời lượng" },
    { start: 1, end: 3, text: "   \n  " },
    { start: 3, end: 4, text: "" },
    { start: 4, end: 6, text: "Có chữ" },
  ];
  assert.equal(cueAt(cues, 0), null);
  assert.equal(cueAt(cues, 2), null);
  assert.equal(cueAt(cues, 3.5), null);
  assert.equal(cueAt(cues, 4.5), cues[3]);
});

test("cueAt handles overlapping cues cleanly", () => {
  const cues: Cue[] = [
    { start: 1.0, end: 5.0, text: "Câu dài hơn" },
    { start: 2.0, end: 3.0, text: "Câu xen ngắn" },
  ];
  assert.equal(cueAt(cues, 1.5), cues[0]);
  assert.equal(cueAt(cues, 2.5), cues[1]);
  assert.equal(cueAt(cues, 3.5), cues[0]);
  assert.equal(cueAt(cues, 5.0), null);
});

test("cueAt handles identical start times when the later cue is blank", () => {
  const cues: Cue[] = [
    { start: 2.0, end: 4.0, text: "Câu thật" },
    { start: 2.0, end: 3.0, text: "   " },
  ];
  assert.equal(cueAt(cues, 2.5), cues[0]);
});

test("cueTimeForFrame uses currentTime when paused or seeking and mediaTime while playing", () => {
  assert.equal(cueTimeForFrame({ paused: true, seeking: false, currentTime: 1.007, mediaTime: 0.967 }), 1.007);
  assert.equal(cueTimeForFrame({ paused: false, seeking: true, currentTime: 4.5, mediaTime: 4.46 }), 4.5);
  assert.equal(cueTimeForFrame({ paused: true, seeking: true, currentTime: 2.0, mediaTime: 1.96 }), 2.0);
  assert.equal(cueTimeForFrame({ paused: false, seeking: false, currentTime: 2.05, mediaTime: 2.02 }), 2.02);
});

test("cueTimeForFrame falls back to currentTime while playing when video frame drifts past threshold", () => {
  // 0.03s drift stays on the presented frame time to avoid backward flicker.
  assert.equal(cueTimeForFrame({ paused: false, seeking: false, currentTime: 5.03, mediaTime: 5.0 }), 5.0);
  // 0.3s drift (sparse frames or audio past last video frame) switches to currentTime.
  assert.equal(cueTimeForFrame({ paused: false, seeking: false, currentTime: 5.3, mediaTime: 5.0 }), 5.3);
  assert.equal(cueTimeForFrame({ paused: false, seeking: false, currentTime: 10.0, mediaTime: 5.0 }), 10.0);
  assert.equal(cueTimeForFrame({ paused: false, seeking: false, currentTime: 5.3, mediaTime: Number.NaN }), 5.3);
});

test("shouldSyncCueOnTimeUpdate skips playing updates only while frames keep up with playback", () => {
  // Recent frame (0.03s ago): let requestVideoFrameCallback drive the cue.
  assert.equal(
    shouldSyncCueOnTimeUpdate({
      paused: false,
      seeking: false,
      hasVideoFrameCallback: true,
      currentTime: 5.03,
      lastFrameTime: 5.0,
    }),
    false,
  );
  // Stale frame (0.3s ago): timeupdate must take over so subtitles do not stall.
  assert.equal(
    shouldSyncCueOnTimeUpdate({
      paused: false,
      seeking: false,
      hasVideoFrameCallback: true,
      currentTime: 5.3,
      lastFrameTime: 5.0,
    }),
    true,
  );
  // No video frame presented yet: allow timeupdate to sync.
  assert.equal(
    shouldSyncCueOnTimeUpdate({
      paused: false,
      seeking: false,
      hasVideoFrameCallback: true,
      currentTime: 1.2,
      lastFrameTime: null,
    }),
    true,
  );
  assert.equal(
    shouldSyncCueOnTimeUpdate({
      paused: false,
      seeking: false,
      hasVideoFrameCallback: false,
      currentTime: 5.03,
      lastFrameTime: 5.0,
    }),
    true,
  );
  assert.equal(
    shouldSyncCueOnTimeUpdate({
      paused: true,
      seeking: false,
      hasVideoFrameCallback: true,
      currentTime: 5.03,
      lastFrameTime: 5.0,
    }),
    true,
  );
  assert.equal(
    shouldSyncCueOnTimeUpdate({
      paused: false,
      seeking: true,
      hasVideoFrameCallback: true,
      currentTime: 5.03,
      lastFrameTime: 5.0,
    }),
    true,
  );
});
