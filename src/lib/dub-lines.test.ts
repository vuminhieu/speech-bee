import assert from "node:assert/strict";
import { test } from "node:test";
import { lineAt, lineProblem, linesFor, mayBeTooLong, needsTranslation, passes, readText, replaceAll, subtitleAt } from "./dub-lines.ts";

const line = (start: number, vi: string, more = {}) => ({ start, end: start + 1, en: "a", vi, oddWord: null, heard: null, onScreen: null, spoken: null, edited: false, skip: false, voice: null, emotion: "usual" as const, placed: null, ...more });

test("the shorter wording is what is read", () => {
  assert.equal(readText(line(0, "đầy đủ", { spoken: "ngắn" })), "ngắn");
  assert.equal(readText(line(0, "đầy đủ")), "đầy đủ");
});

test("only lines that sound wrong are pointed out", () => {
  const placed = (at: number, speed: number) => ({ placed: { at, until: at + 1, speed } });
  assert.equal(lineProblem(line(5, "a", placed(5, 1.2))), null);
  assert.match(lineProblem(line(5, "a", placed(5, 1.35))) ?? "", /nhanh/);
  assert.match(lineProblem(line(5, "a", placed(6.5, 1))) ?? "", /1,5 giây/);
  assert.match(lineProblem(line(5, "", { skip: true })) ?? "", /Chưa dịch/);
  assert.equal(lineProblem(line(5, "", { skip: true, onlySounds: true })), null);
  assert.equal(lineProblem(line(5, "a", { skip: true, ...placed(5, 1.35) })), null);
});

test("a word that does not exist is pointed out until it is gone", () => {
  const odd = line(5, "đốt Quánguyên", { oddWord: "Quánguyên" });
  assert.match(lineProblem(odd) ?? "", /“Quánguyên”/);
  assert.ok(passes(odd, "problems"));
  for (const more of [{ vi: "đốt vườn" }, { spoken: "đốt vườn" }, { edited: true }, { skip: true }]) assert.equal(lineProblem({ ...odd, ...more }), null);
});

test("a subtitle in the picture that says something else is pointed out", () => {
  const other = line(5, "Cháy người", { onScreen: "三千" });
  assert.match(lineProblem(other) ?? "", /三千/);
  for (const more of [{ edited: true }, { skip: true }, { onScreen: null }]) assert.equal(lineProblem({ ...other, ...more }), null);
});

test("the line at a time of the video is found", () => {
  const lines = [line(1, "a"), line(4, "b"), line(9, "c")];
  assert.deepEqual([0, 1, 3.9, 4, 100].map((seconds) => lineAt(lines, seconds)), [-1, 0, 0, 1, 2]);
  assert.equal(lineAt([], 5), -1);
});

test("text is replaced everywhere and counted", () => {
  const lines = [line(0, "Pete và Pete"), line(1, "không có"), line(2, "dài", { spoken: "chào pete" })];
  assert.deepEqual(replaceAll(lines, "Pete", "Peter", true), { changes: [{ index: 0, vi: "Peter và Peter" }], count: 2 });
  assert.deepEqual(replaceAll(lines, "Pete", "Peter", false).changes.map((c) => c.vi), ["Peter và Peter", "chào Peter"]);
  assert.deepEqual(replaceAll(lines, "", "x", false), { changes: [], count: 0 });
});

test("signs are taken as they are and accents match in both forms", () => {
  assert.equal(replaceAll([line(0, "giá 5$ (rẻ)")], "5$ (", "$& (", true).changes[0].vi, "giá $& (rẻ)");
  const apart = "Hải".normalize("NFD");
  assert.equal(replaceAll([line(0, `anh ${apart}`)], "Hải", "Nam", true).changes[0].vi, "anh Nam");
  assert.equal(replaceAll([line(0, "ĐỨC")], "đức", "An", false).count, 1);
});

test("a line that was emptied on purpose is no problem", () => {
  assert.equal(lineProblem(line(5, "", { edited: true })), null);
});

test("lines are filtered by what was done to them", () => {
  const short = line(0, "đầy đủ", { spoken: "ngắn" });
  assert.deepEqual([short, line(1, "a"), line(2, "a", { spoken: "a" })].map((l) => passes(l, "shortened")), [true, false, false]);
  // Those are in a list of their own.
  assert.ok(!passes(short, "removed"));
  assert.ok(!passes({ ...short, skip: true }, "shortened") && passes(short, "all") && !passes(short, "problems"));
});

test("subtitles follow the reading, not the original voice", () => {
  const placed = (at: number, until: number) => ({ placed: { at, until, speed: 1 } });
  const lines = [line(1, "a", placed(1, 3)), line(4, "b", placed(3.7, 4.5)), line(9, "c", { skip: true }), line(12, "d")];
  assert.deepEqual([0, 1, 2.9, 3.2, 3.8, 4.6, 9.5, 12.5].map((s) => subtitleAt(lines, s)), [null, "a", "a", null, "b", null, null, "d"]);
});

test("a line waits for a translation unless the user decided otherwise", () => {
  const lines = [line(0, ""), line(0, "a"), line(0, "", { skip: true }), line(0, "", { edited: true })];
  assert.deepEqual(lines.map(needsTranslation), [true, false, false, false]);
  // The user brought Vietnamese subtitles, so there is nothing to translate from.
  assert.ok(!needsTranslation(line(0, "", { en: "" })));
  assert.match(lineProblem(lines[0]) ?? "", /Chờ dịch lại/);
  assert.ok(passes(lines[0], "problems"));
});

test("lines that may not fit are pointed out before they are read", () => {
  // Three seconds of reading.
  const long = line(0, "a".repeat(51));
  assert.equal(mayBeTooLong(long, line(1, "b")), true);
  // It may use the pause after it.
  assert.equal(mayBeTooLong(long, line(4, "b")), false);
  assert.equal(mayBeTooLong(long, undefined), true);
  assert.equal(mayBeTooLong(line(0, "ngắn"), undefined), false);
  assert.equal(mayBeTooLong({ ...long, skip: true }, line(1, "b")), false);
  assert.ok(passes(long, "long", true) && !passes(long, "long", false) && !passes(long, "problems", true));
});

test("without a voice the full translation is shown while the original is said", () => {
  const lines = [line(1, "đầy đủ", { spoken: "ngắn", placed: { at: 3, until: 4, speed: 1.35 } }), line(5, "a".repeat(34)), line(6.5, "b".repeat(34))];
  assert.equal(linesFor("both", lines, 60), lines);
  const shown = linesFor("subtitles", lines, 7);
  // As long as it takes to read, but not into the next line or beyond the video.
  assert.deepEqual(shown.map(({ placed }) => [placed?.at, placed?.until]), [[1, 2], [5, 6.5], [6.5, 7]]);
  assert.deepEqual([1.5, 3.5, 6.4, 6.6].map((s) => subtitleAt(shown, s)?.slice(0, 3) ?? null), ["đầy", null, "aaa", "bbb"]);
  assert.ok(shown.every((l) => lineProblem(l) === null && !passes(l, "shortened")));
  assert.match(lineProblem(line(5, "", { skip: true }), false) ?? "", /không có phụ đề/);
});
