import assert from "node:assert/strict";
import { test } from "node:test";
import { CATCH_UP, clampTime, DEFAULT_SOUND, farFor, isPlayerSound, SPEEDS, voiceRate } from "./player-sync.ts";

test("jump threshold tightens above 1x speed", () => {
  assert.equal(farFor(1), 0.8);
  assert.equal(farFor(1.25), 0.25);
  assert.equal(farFor(1.5), 0.25);
});

test("voiceRate stays exact inside the 0.03s deadband and caps adjustment at 8%", () => {
  for (const speed of SPEEDS) {
    assert.equal(voiceRate(speed, 0), speed);
    assert.equal(voiceRate(speed, 0.029), speed);
    assert.equal(voiceRate(speed, -0.029), speed);
    // Mid-range proportional catch-up: behind = 0.08 -> fix = 0.04
    assert.ok(Math.abs(voiceRate(speed, 0.08) - speed * 1.04) < 1e-12);
    assert.ok(Math.abs(voiceRate(speed, -0.08) - speed * 0.96) < 1e-12);
    // Capped at +/- CATCH_UP (8%)
    assert.ok(Math.abs(voiceRate(speed, 0.5) - speed * (1 + CATCH_UP)) < 1e-12);
    assert.ok(Math.abs(voiceRate(speed, -0.5) - speed * (1 - CATCH_UP)) < 1e-12);
  }
});

test("isPlayerSound accepts valid levels and rejects malformed stored data", () => {
  assert.equal(isPlayerSound(DEFAULT_SOUND), true);
  assert.equal(isPlayerSound({ volume: 0, muted: true }), true);
  assert.equal(isPlayerSound({ volume: 0.65, muted: false }), true);
  for (const bad of [null, undefined, "1", {}, { volume: -0.1, muted: false }, { volume: 1.1, muted: false }, { volume: Number.NaN, muted: false }, { volume: 0.5, muted: "no" }]) {
    assert.equal(isPlayerSound(bad), false);
  }
});

test("clampTime keeps seek positions within video bounds", () => {
  assert.equal(clampTime(-5, 120), 0);
  assert.equal(clampTime(0, 120), 0);
  assert.equal(clampTime(42.3, 120), 42.3);
  assert.equal(clampTime(150, 120), 120);
  assert.equal(clampTime(Number.NaN, 120), 0);
  assert.equal(clampTime(15, 0), 15);
  assert.equal(clampTime(-1, 0), 0);
});
