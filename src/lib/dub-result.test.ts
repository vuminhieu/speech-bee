import assert from "node:assert/strict";
import { test } from "node:test";
import { stepsFor, voiceLeft, workSeconds } from "./dub-result.ts";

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

test("a voice that has to be read before the export is announced", () => {
  const line = (spoken: string | null, more = {}) => ({ vi: "a", skip: false, spoken, ...more });
  const finished = ["listen", "translate"] as const;
  const lines = [line(null), line(null, { skip: true }), line(null, { vi: "" }), line("a")];
  assert.equal(voiceLeft({ finished, lines }, "subtitles"), null);
  assert.deepEqual(voiceLeft({ finished, lines }, "both"), { lines: 1, share: 0.5 });
  // Another voice was chosen: everything is read again.
  assert.deepEqual(voiceLeft({ finished, lines: [line(null), line(null)] }, "voice"), { lines: 2, share: 1 });
  assert.equal(voiceLeft({ finished, lines: [line("a")] }, "both"), null);
  assert.equal(voiceLeft({ finished: [...finished, "read"], lines }, "both"), null);
});

test("listening to Chinese takes longer, and nothing else does", () => {
  const [english, chinese] = [workSeconds(1000, "both", false), workSeconds(1000, "both", false, "chinese")];
  assert.ok(Math.abs(chinese.untilReview - english.untilReview - 280) < 1);
  assert.ok(Math.abs(chinese.all - chinese.untilReview - (english.all - english.untilReview)) < 1e-9);
  const japanese = workSeconds(1000, "both", false, "japanese");
  assert.ok(japanese.untilReview > english.untilReview && japanese.untilReview - english.untilReview < 10);
});
