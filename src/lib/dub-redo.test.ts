import assert from "node:assert/strict";
import { test } from "node:test";
import { asksForTranslation, canTranslateAgain, describeWork, isUpToDate, type Redo, redoWork } from "./dub-redo.ts";
import { workSeconds } from "./dub-result.ts";
import type { DubbingSettings, DubbingStep } from "./dubbing-api.ts";
import { USUAL_LOOK } from "./dub-look.ts";

const ALL: DubbingStep[] = ["listen", "translate", "read", "removeVoice", "mix", "write"];
const line = (more = {}) => ({ en: "One.", vi: "một", skip: false, edited: false, spoken: "một", voice: null, ...more });
const settings: DubbingSettings = { kind: "film", notes: "", names: [], voice: "a", originalVoice: "quiet", adds: "both", burnSubtitles: false, look: USUAL_LOOK };
const project = { ...settings, language: "english" as const, finished: ALL, trimmed: false, source: { seconds: 1000 }, exported: true, lastVideo: "a.mp4", lines: [line(), line({ edited: true }), line({ voice: "b" }), line({ skip: true })] };
const VIDEO: Redo = { from: "video" };
const names = (redo: Redo, more: Partial<DubbingSettings> = {}, stop = false) => redoWork(project, { ...settings, ...more }, redo, stop).steps.map(({ step }) => step);

test("only what an option matters for is done again", () => {
  assert.deepEqual(names(VIDEO, { burnSubtitles: true }), ["write"]);
  assert.deepEqual(names(VIDEO, { originalVoice: "removed" }), ["mix", "write"]);
  // A line with a voice of its own keeps it.
  assert.deepEqual(redoWork(project, { ...settings, voice: "c" }, VIDEO, false).steps, [{ step: "read", lines: 2 }, { step: "mix", lines: null }, { step: "write", lines: null }]);
  assert.deepEqual(names(VIDEO, { voice: "c", adds: "subtitles" }), ["write"]);
  assert.deepEqual(redoWork({ ...project, trimmed: true }, settings, VIDEO, false).steps.map(({ step }) => step), ["removeVoice", "mix", "write"]);
});

test("a new translation keeps the user's own lines and can stop for the review", () => {
  const { steps } = redoWork(project, settings, { from: "translation" }, false);
  assert.deepEqual(steps, [{ step: "translate", lines: 2 }, { step: "read", lines: 2 }, { step: "mix", lines: null }, { step: "write", lines: null }]);
  assert.deepEqual(names({ from: "translation" }, {}, true), ["translate"]);
  assert.equal(describeWork(steps, false), "Dịch 2 câu → Đọc 2 câu → Ghép tiếng → Ghi video");
  assert.equal(canTranslateAgain({ lines: [line({ edited: true }), line({ en: "" })] }), false);
});

test("new words start from the beginning, or where the file leaves off", () => {
  const words = (subtitles: { path: string | null; vietnamese: boolean; inVideo?: boolean } | null): Redo => ({ from: "words", language: "english", subtitles });
  assert.deepEqual(names(words(null)), ALL);
  // They still have to be taken out of the video, which is quicker than listening to Chinese but not nothing.
  assert.deepEqual(names(words({ path: null, vietnamese: false, inVideo: true })), ALL);
  assert.deepEqual(names(words({ path: "a.srt", vietnamese: false })), ALL.slice(1));
  assert.deepEqual(names(words({ path: "a.srt", vietnamese: true })), ALL.slice(2));
  assert.deepEqual(names(words({ path: "a.srt", vietnamese: true }), {}, true), []);
  assert.ok(Math.abs(redoWork(project, settings, words(null), false).seconds - workSeconds(1000, "both", false).all) < 1e-6);
});

test("names, notes and the kind of video only matter to the translator", () => {
  assert.equal(asksForTranslation(settings, { ...settings, notes: " " }), false);
  assert.equal(asksForTranslation(settings, { ...settings, kind: "talk" }), true);
  assert.equal(asksForTranslation(settings, { ...settings, names: [{ name: " ", heard: "" }] }), false, "an empty row");
  assert.equal(asksForTranslation(settings, { ...settings, names: [{ name: "Anna", heard: "" }] }), true);
  // The video was deleted, so there is something to make.
  assert.equal(isUpToDate({ ...project, lastVideo: null }, settings, VIDEO), false);
  assert.equal(isUpToDate(project, { ...settings, kind: "talk" }, VIDEO), true);
  assert.equal(isUpToDate(project, { ...settings, kind: "talk" }, { from: "translation" }), false);
  // How subtitles look is not seen in a layer.
  const look = { ...USUAL_LOOK, size: 25 };
  assert.equal(isUpToDate(project, { ...settings, look }, VIDEO), true);
  assert.equal(isUpToDate({ ...project, burnSubtitles: true }, { ...settings, burnSubtitles: true, look }, VIDEO), false);
});

test("redo estimates apply the translation factor only when translating", () => {
  const words = { from: "words", language: "english", subtitles: null } as const;
  assert.ok(Math.abs(redoWork(project, settings, words, false, 2).seconds - workSeconds(1000, "both", false, "english", false, 2).all) < 1e-6);

  // Stopping for review when re-translating only includes the translation step, so factor 2 doubles it.
  const normalTranslate = redoWork(project, settings, { from: "translation" }, true, 1).seconds;
  const slowerTranslate = redoWork(project, settings, { from: "translation" }, true, 2).seconds;
  assert.ok(Math.abs(slowerTranslate - normalTranslate * 2) < 1e-6);

  // Re-making only the video does not translate, so the factor has no effect.
  assert.equal(redoWork(project, { ...settings, burnSubtitles: true }, VIDEO, false, 2).seconds, redoWork(project, { ...settings, burnSubtitles: true }, VIDEO, false, 1).seconds);
});
