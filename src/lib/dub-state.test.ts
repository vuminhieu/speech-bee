import assert from "node:assert/strict";
import { test } from "node:test";
import { soundNotice, stateOf } from "./dub-state.ts";

const item = { problem: null, exported: false, trimmed: false, nextStep: "read", translated: 3, lines: 4 } as const;
const sound = { path: "dubbed.wav", version: 1 };

test("a trimmed dubbing is still an exported one", () => {
  assert.match(stateOf({ ...item, exported: true, trimmed: true, nextStep: null }), /^Đã xuất video/);
  // Making it again was stopped halfway.
  assert.match(stateOf({ ...item, exported: true, trimmed: true, nextStep: "mix" }), /^Đã xuất video/);
  assert.match(stateOf({ ...item, trimmed: true }), /dựng lại/);
});

test("other states are named by what is left", () => {
  assert.equal(stateOf({ ...item, exported: true, nextStep: null }), "Đã xuất video");
  assert.equal(stateOf({ ...item, nextStep: "translate" }), "Mới dịch 75%");
  assert.equal(stateOf({ ...item, nextStep: "write" }), "Sẵn sàng xuất");
  assert.equal(stateOf(item), "Chưa đọc xong");
  assert.equal(stateOf({ ...item, problem: "hỏng" }), "hỏng");
});

test("after trimming no button writes another video", () => {
  for (const nextStep of [null, "read", "removeVoice", "mix", "write"] as const) {
    assert.equal(soundNotice({ trimmed: true, nextStep, sound: null })?.action, "makeSound");
  }
});

test("without trimming the notice is as before", () => {
  assert.equal(soundNotice({ trimmed: false, nextStep: null, sound }), null);
  assert.equal(soundNotice({ trimmed: false, nextStep: "write", sound }), null);
  assert.equal(soundNotice({ trimmed: false, nextStep: "read", sound })?.button, "Cập nhật giọng");
  assert.equal(soundNotice({ trimmed: false, nextStep: "read", sound: null })?.action, "run");
});
