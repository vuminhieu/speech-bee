import assert from "node:assert/strict";
import { test } from "node:test";
import { aheadText, canReadAhead, groupOf, hasUnexported, hasVideo, soundNotice, stateOf } from "./dub-state.ts";

const item = { problem: null, exported: false, placesToWatch: 0, trimmed: false, nextStep: "read", waitsForReview: false, translated: 3, lines: 4 } as const;
const sound = { path: "dubbed.wav", version: 1 };

test("only a translation that waits and gets a voice is read ahead", () => {
  const waiting = { adds: "both", waitsForReview: true, videoFound: true } as const;
  assert.ok(canReadAhead(waiting) && canReadAhead({ ...waiting, adds: "voice" }));
  assert.ok(!canReadAhead({ ...waiting, adds: "subtitles" }) && !canReadAhead({ ...waiting, waitsForReview: false }) && !canReadAhead({ ...waiting, videoFound: false }));
  assert.match(aheadText({ done: 412, total: 1608 }), /412\/1\.608 câu/);
  assert.match(aheadText({ done: 3, total: 3 }), /^Đã đọc sẵn/);
});

test("a trimmed dubbing is still an exported one", () => {
  assert.match(stateOf({ ...item, exported: true, trimmed: true, nextStep: null }), /^Đã xuất video/);
  // Making it again was stopped halfway.
  assert.match(stateOf({ ...item, exported: true, trimmed: true, nextStep: "mix" }), /^Đã xuất video/);
  assert.match(stateOf({ ...item, trimmed: true }), /dựng lại/);
});

test("other states are named by what is left", () => {
  assert.equal(stateOf({ ...item, exported: true, nextStep: null }), "Đã xuất video");
  assert.equal(stateOf({ ...item, exported: true, placesToWatch: 2, trimmed: true, nextStep: null }), "2 chỗ nên xem lại");
  assert.equal(stateOf({ ...item, nextStep: "translate" }), "Mới dịch 75%");
  assert.equal(stateOf({ ...item, nextStep: "write" }), "Sẵn sàng xuất");
  assert.equal(stateOf(item), "Chưa đọc xong");
  assert.equal(stateOf({ ...item, problem: "hỏng" }), "hỏng");
});

test("after trimming no button writes another video", () => {
  for (const nextStep of [null, "read", "removeVoice", "mix", "write"] as const) {
    assert.equal(soundNotice({ adds: "both", outdatedWords: false, waitsForReview: false, trimmed: true, nextStep, sound: null })?.action, "makeSound");
  }
});

test("without trimming the notice is as before", () => {
  assert.equal(soundNotice({ adds: "both", outdatedWords: false, waitsForReview: false, trimmed: false, nextStep: null, sound }), null);
  assert.equal(soundNotice({ adds: "both", outdatedWords: false, waitsForReview: false, trimmed: false, nextStep: "write", sound }), null);
  assert.equal(soundNotice({ adds: "both", outdatedWords: false, waitsForReview: false, trimmed: false, nextStep: "read", sound })?.button, "Cập nhật giọng");
  assert.equal(soundNotice({ adds: "both", outdatedWords: false, waitsForReview: false, trimmed: false, nextStep: "read", sound: null })?.action, "run");
});

test("a translation that waits is named, and only the approval goes on from there", () => {
  assert.equal(stateOf({ ...item, waitsForReview: true }), "Chờ duyệt bản dịch");
  assert.equal(stateOf({ ...item, waitsForReview: true, trimmed: true }), "Chờ duyệt bản dịch");
  assert.equal(stateOf({ ...item, waitsForReview: true, problem: "hỏng" }), "hỏng");
  for (const trimmed of [true, false]) {
    for (const old of [sound, null]) assert.equal(soundNotice({ adds: "both", outdatedWords: false, waitsForReview: true, trimmed, nextStep: "read", sound: old }), null);
  }
});

test("changed words are pointed out, also in a finished video", () => {
  const project = { adds: "both", waitsForReview: false, trimmed: false, sound, outdatedWords: true } as const;
  for (const nextStep of [null, "mix", "write"] as const) assert.equal(soundNotice({ ...project, nextStep })?.action, "readAgain");
  assert.equal(soundNotice({ ...project, nextStep: null, trimmed: true })?.action, "readAgain");
  assert.equal(soundNotice({ ...project, nextStep: "read", waitsForReview: true }), null);
});

test("a video that keeps its sound has no notice about a voice", () => {
  for (const nextStep of [null, "write"] as const) {
    for (const trimmed of [true, false]) assert.equal(soundNotice({ adds: "subtitles", outdatedWords: true, waitsForReview: false, trimmed, nextStep, sound }), null);
  }
});

test("hasVideo and hasUnexported detect previous exports and pending changes", () => {
  const base = { waitsForReview: false, exported: false, lastVideo: null, exports: [] };
  assert.equal(hasVideo(base), false);
  assert.equal(hasUnexported(base), false);
  assert.equal(hasUnexported(base, true), false);

  const exported = { ...base, exported: true, lastVideo: "film (tiếng Việt).mp4" };
  assert.equal(hasVideo(exported), true);
  assert.equal(hasUnexported(exported), false);
  assert.equal(hasUnexported(exported, true), true);

  const changed = { ...base, exported: false, exports: [{ path: "gone.mp4" }] };
  assert.equal(hasVideo(changed), true);
  assert.equal(hasUnexported(changed), true);
  assert.equal(hasUnexported({ ...changed, waitsForReview: true }), false);
});

test("each video belongs to the group its state says", () => {
  assert.equal(groupOf(item), "open");
  assert.equal(groupOf({ ...item, waitsForReview: true }), "waiting");
  assert.equal(groupOf({ ...item, exported: true, waitsForReview: true }), "done");
  assert.equal(groupOf({ ...item, exported: true, problem: "hỏng" }), "open");
});
