import assert from "node:assert/strict";
import { test } from "node:test";
import { stepSeconds, stepsFor, translateFactor, workSeconds } from "./dub-result.ts";

test("subtitles only take a third of the time, and drawing them takes longer", () => {
  const whole = workSeconds(1000, "both", false);
  assert.equal(Math.round(whole.all), 560);
  assert.ok(Math.abs(whole.all - whole.untilReview - 381) < 1);
  assert.equal(workSeconds(1000, "voice", true).all, whole.all, "nothing is drawn without subtitles");
  assert.ok(workSeconds(1000, "subtitles", false).all < whole.all * 0.36);
  assert.ok(Math.abs(workSeconds(1000, "subtitles", true).all - workSeconds(1000, "subtitles", false).all - 90) < 1);
  assert.equal(workSeconds(1000, "subtitles", false).untilReview, whole.untilReview);
});

test("only steps that are done are listed", () => {
  assert.deepEqual(stepsFor("subtitles"), ["listen", "translate", "write"]);
  assert.equal(stepsFor("voice").length, 6);
});

test("listening to Chinese takes longer, and nothing else does", () => {
  const [english, chinese] = [workSeconds(1000, "both", false), workSeconds(1000, "both", false, "chinese")];
  assert.ok(Math.abs(chinese.untilReview - english.untilReview - 280) < 1);
  assert.ok(Math.abs(chinese.all - chinese.untilReview - (english.all - english.untilReview)) < 1e-9);
  const japanese = workSeconds(1000, "both", false, "japanese");
  assert.ok(japanese.untilReview > english.untilReview && japanese.untilReview - english.untilReview < 10);
});

test("a slower translation factor only increases the translation step", () => {
  assert.equal(translateFactor(undefined), 1);
  assert.equal(translateFactor(false), 1);
  assert.equal(translateFactor(true), 2);

  // Default matches factor 1 verbatim.
  assert.deepEqual(workSeconds(1000, "both", false), workSeconds(1000, "both", false, "english", false, 1));
  assert.equal(stepSeconds(1000, "translate", "both", false, "english"), stepSeconds(1000, "translate", "both", false, "english", false, 1));

  // Factor 2 doubles only translate; every other step stays unchanged.
  const normalTranslate = stepSeconds(1000, "translate", "both", false, "english", false, 1);
  assert.equal(stepSeconds(1000, "translate", "both", false, "english", false, 2), normalTranslate * 2);
  for (const step of ["listen", "read", "removeVoice", "mix", "write"] as const) {
    assert.equal(
      stepSeconds(1000, step, "both", true, "chinese", false, 2),
      stepSeconds(1000, step, "both", true, "chinese", false, 1),
      step,
    );
  }

  const normal = workSeconds(1000, "both", false, "english", false, 1);
  const slower = workSeconds(1000, "both", false, "english", false, 2);
  assert.ok(Math.abs(slower.all - normal.all - normalTranslate) < 1e-9);
  assert.ok(Math.abs(slower.untilReview - normal.untilReview - normalTranslate) < 1e-9);
  assert.ok(Math.abs(slower.all - slower.untilReview - (normal.all - normal.untilReview)) < 1e-9);
});
