import assert from "node:assert/strict";
import { test } from "node:test";
import {
  choicesAfterReplacementChange,
  clampSearchText,
  emptiesLine,
  findHits,
  hitContext,
  isHitEnabled,
  isReplaceStale,
  isSameFindAndReplace,
  MAX_PREVIEW_REPLACEMENT,
  MAX_SEARCH_LENGTH,
  nextSearchText,
  previewReplacement,
  remapChoicesAfterSingle,
  remapSwaps,
  setAllHitChoices,
  swapsFor,
  toggleHitChoice,
  undoSwaps,
  unreadableReason,
  willExceedSearchLimit,
  type DoneReplace,
} from "./dub-find.ts";

const line = (start: number, vi: string, more = {}) => ({
  start,
  end: start + 1,
  en: "Hello friend",
  vi,
  oddWord: null,
  heard: null,
  onScreen: null,
  spoken: null,
  edited: false,
  skip: false,
  voice: null,
  emotion: "usual" as const,
  placed: null,
  ...more,
});

test("counts every hit separately, including two hits in one line", () => {
  const lines = [line(0, "Pete gặp Pete ở nhà"), line(1, "không có"), line(2, "chào pete")];
  const exact = findHits(lines, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  assert.equal(exact.length, 2);
  assert.deepEqual(exact.map((h) => [h.index, h.part, h.start, h.found]), [
    [0, "both", 0, "Pete"],
    [0, "both", 9, "Pete"],
  ]);

  const insensitive = findHits(lines, "Pete", { in: "vi", matchCase: false, replacement: "Peter" });
  assert.equal(insensitive.length, 3);
  assert.equal(insensitive[2].index, 2);
  assert.equal(insensitive[2].found, "pete");

  // Empty search returns nothing.
  assert.deepEqual(findHits(lines, "", { in: "vi", matchCase: false, replacement: "x" }), []);
});

test("shortened lines handle all four cases without losing full translation", () => {
  const lines = [
    // 1. Not shortened (spoken == null)
    line(0, "chào Pete"),
    // 2. Shortened, matches in both short and full
    line(1, "chào anh Pete rất nhiều", { spoken: "chào Pete" }),
    // 3. Shortened, matches only in full
    line(2, "cảm ơn anh Pete nhiều lắm", { spoken: "cảm ơn nhé" }),
    // 4. Shortened, matches only in short
    line(3, "cảm ơn cậu nhiều lắm", { spoken: "cảm ơn Pete" }),
  ];
  const hits = findHits(lines, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  assert.deepEqual(
    hits.map((h) => [h.index, h.part]),
    [
      [0, "both"],
      [1, "short"],
      [1, "full"],
      [2, "full"],
      [3, "short"],
    ],
  );

  const swaps = swapsFor(lines, hits, "Peter");
  assert.equal(swaps.length, 4);
  assert.deepEqual(swaps[0].next, { vi: "chào Peter", spoken: null, edited: true });
  assert.deepEqual(swaps[1].next, { vi: "chào anh Peter rất nhiều", spoken: "chào Peter", edited: true });
  assert.deepEqual(swaps[2].next, { vi: "cảm ơn anh Peter nhiều lắm", spoken: "cảm ơn nhé", edited: true });
  assert.deepEqual(swaps[3].next, { vi: "cảm ơn cậu nhiều lắm", spoken: "cảm ơn Peter", edited: true });
});

test("unchecking one hit and replacing a single hit in a line with two matches only changes the chosen hit", () => {
  const lines = [line(0, "cảm ơn an và nói với an")];
  const hits = findHits(lines, "an", { in: "vi", matchCase: true, replacement: "anh" });
  assert.equal(hits.length, 2);

  // Replace only the first hit (A3-04).
  const firstOnly = swapsFor(lines, [hits[0]], "anh");
  assert.equal(firstOnly[0].next.vi, "cảm ơn anh và nói với an");

  // Uncheck the first hit, replace all remaining (A3-03).
  const secondOnly = swapsFor(lines, [hits[1]], "anh");
  assert.equal(secondOnly[0].next.vi, "cảm ơn an và nói với anh");
});

test("Pete -> Peter marks existing Peter occurrences as unlikely so they are unchecked by default", () => {
  const lines = [line(0, "Peter gặp Pete")];
  const hits = findHits(lines, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  assert.deepEqual(
    hits.map((h) => [h.start, h.likely]),
    [
      [0, false],
      [10, true],
    ],
  );

  // Single-hit replacement preserves manual toggle on the other hit.
  const two = [line(0, "Pete và Pete")];
  const beforeHits = findHits(two, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  // User manually unchecked the second hit.
  const choices = toggleHitChoice(beforeHits[1], new Map());
  const afterLines = [line(0, "Peter và Pete", { edited: true })];
  const afterHits = findHits(afterLines, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  const nextChoices = remapChoicesAfterSingle(beforeHits, beforeHits[0], afterHits, choices, "Peter");
  // New hit 0 ("Peter") is unlikely and not overridden -> off.
  assert.equal(isHitEnabled(afterHits[0], nextChoices), false);
  // New hit 1 ("Pete") was unchecked before -> remains off!
  assert.equal(isHitEnabled(afterHits[1], nextChoices), false);
});

test("unchecking a hit before typing replacement keeps it off and never produces Peterr", () => {
  const lines = [line(0, "Peter gặp Pete")];
  const initialHits = findHits(lines, "Pete", { in: "vi", matchCase: true, replacement: "" });
  assert.deepEqual(initialHits.map((h) => h.likely), [true, true]);

  // Step 1: User unchecks the first hit ("Pete" inside "Peter").
  let choices = toggleHitChoice(initialHits[0], new Map());
  assert.deepEqual(initialHits.map((h) => isHitEnabled(h, choices)), [false, true]);

  // Step 2: User types "Peter" into replacement -> first hit must STAY off.
  choices = choicesAfterReplacementChange(choices);
  const afterTypeHits = findHits(lines, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  assert.deepEqual(afterTypeHits.map((h) => isHitEnabled(h, choices)), [false, true]);

  // Step 3: Replace selected -> "Peter gặp Peter" (not "Peterr gặp Peter").
  const selected = afterTypeHits.filter((h) => isHitEnabled(h, choices));
  assert.equal(swapsFor(lines, selected, "Peter")[0].next.vi, "Peter gặp Peter");

  // Step 4: Clicking Select All then editing replacement lets auto-off rule run again.
  const allOn = setAllHitChoices(afterTypeHits, true);
  assert.deepEqual(afterTypeHits.map((h) => isHitEnabled(h, allOn)), [true, true]);
  const afterRepEdit = choicesAfterReplacementChange(allOn);
  assert.deepEqual(afterTypeHits.map((h) => isHitEnabled(h, afterRepEdit)), [false, true]);
});

test("switching search term never carries over an unchecked choice to another word", () => {
  const lines = [line(0, "Pete và Tom"), line(1, "Tom ơi")];
  const peteHits = findHits(lines, "Pete", { in: "vi", matchCase: true, replacement: "" });
  const choices = toggleHitChoice(peteHits[0], new Map());
  assert.equal(isHitEnabled(peteHits[0], choices), false);

  // Even before clearing choices, keys for "Tom" do not collide with "Pete".
  const tomHits = findHits(lines, "Tom", { in: "vi", matchCase: true, replacement: "Tí" });
  assert.notEqual(peteHits[0].key, tomHits[0].key);
  assert.deepEqual(tomHits.map((h) => isHitEnabled(h, choices)), [true, true]);
  const swaps = swapsFor(lines, tomHits.filter((h) => isHitEnabled(h, choices)), "Tí");
  assert.deepEqual(swaps.map((s) => s.next.vi), ["Pete và Tí", "Tí ơi"]);
});

test("non-matching queries return empty hits and no swaps", () => {
  const lines = [line(0, "chào pete", { en: "Hello world" })];
  assert.deepEqual(findHits(lines, "không tồn tại", { in: "vi", matchCase: false, replacement: "x" }), []);
  assert.deepEqual(findHits(lines, "PETE", { in: "vi", matchCase: true, replacement: "x" }), []);
  assert.deepEqual(findHits(lines, "missing", { in: "original", matchCase: false, replacement: "x" }), []);
  assert.deepEqual(swapsFor(lines, [], "x"), []);
});

test("special regex characters, NFD accents, and case-insensitive Vietnamese match as before", () => {
  const special = [line(0, "giá 5$ (rẻ)")];
  const h1 = findHits(special, "5$ (", { in: "vi", matchCase: true, replacement: "$& (" });
  assert.equal(swapsFor(special, h1, "$& (")[0].next.vi, "giá $& (rẻ)");

  const nfdLine = line(0, `anh ${"Hải".normalize("NFD")}`);
  const h2 = findHits([nfdLine], "Hải", { in: "vi", matchCase: true, replacement: "Nam" });
  const s2 = swapsFor([nfdLine], h2, "Nam");
  // `expected.vi` keeps the original raw string so Rust equality matches.
  assert.equal(s2[0].expected.vi, nfdLine.vi);
  assert.equal(s2[0].next.vi, "anh Nam");

  const upper = [line(0, "ĐỨC")];
  const h3 = findHits(upper, "đức", { in: "vi", matchCase: false, replacement: "An" });
  assert.equal(h3.length, 1);
  assert.equal(swapsFor(upper, h3, "An")[0].next.vi, "An");
});

test("replacing with empty text is allowed and flags lines that become empty", () => {
  const lines = [line(0, "an"), line(1, "chào an")];
  const hits = findHits(lines, "an", { in: "vi", matchCase: true, replacement: "" });
  assert.equal(emptiesLine(lines[0], [hits[0]], ""), true);
  assert.equal(emptiesLine(lines[1], [hits[1]], ""), false);
  const swaps = swapsFor(lines, hits, "");
  assert.equal(swaps[0].next.vi, "");
  assert.equal(swaps[1].next.vi, "chào");
});

test("emptying full translation of a shortened line warns and clears spoken", () => {
  const shortened = [line(0, "Cảm ơn Pete", { spoken: "Cảm ơn" })];
  const hits = findHits(shortened, "Cảm ơn Pete", { in: "vi", matchCase: true, replacement: "" });
  assert.equal(emptiesLine(shortened[0], hits, ""), true);
  const swaps = swapsFor(shortened, hits, "");
  assert.deepEqual(swaps[0].next, { vi: "", spoken: null, edited: true });
});

test("finding in original words returns matching lines without producing swaps", () => {
  const lines = [line(0, "Xin chào", { en: "Hello friend" }), line(1, "Tạm biệt", { en: "Goodbye FRIEND" })];
  const hits = findHits(lines, "friend", { in: "original", matchCase: false, replacement: "x" });
  assert.deepEqual(hits.map((h) => [h.index, h.part, h.found]), [
    [0, "original", "friend"],
    [1, "original", "FRIEND"],
  ]);
  assert.deepEqual(swapsFor(lines, hits, "x"), []);
});

test("same find and replace detection locks no-op replacements", () => {
  const lines = [line(0, "chào an")];
  const hits = findHits(lines, "an", { in: "vi", matchCase: true, replacement: "an" });
  assert.equal(isSameFindAndReplace("an", "an", true, hits), true);
  assert.equal(isSameFindAndReplace("an", "anh", true, hits), false);
  // Case-insensitive capitalization fix ("an" -> "An") is allowed when hit differs in case.
  const capHits = findHits(lines, "An", { in: "vi", matchCase: false, replacement: "An" });
  assert.equal(isSameFindAndReplace("An", "An", false, capHits), false);
});

test("undoSwaps tracks shifted lines and reports deleted or split lines in gone", () => {
  const afterLines = [
    line(0, "câu đầu"),
    line(1, "chào Peter", { spoken: "Peter", edited: true }),
    line(2, "tạm biệt Peter", { edited: true }),
  ];
  const done: DoneReplace = {
    lines: afterLines,
    records: [
      {
        index: 1,
        start: 1,
        end: 2,
        before: { vi: "chào Pete", spoken: "Pete", edited: false },
        after: { vi: "chào Peter", spoken: "Peter", edited: true },
      },
      {
        index: 2,
        start: 2,
        end: 3,
        before: { vi: "tạm biệt Pete", spoken: null, edited: false },
        after: { vi: "tạm biệt Peter", spoken: null, edited: true },
      },
    ],
  };

  // Line 0 was deleted (shifting line 1 to index 0) and line 2 was deleted.
  const now = [afterLines[1]];
  const { swaps, gone } = undoSwaps(done, now);
  assert.equal(gone, 1);
  assert.equal(swaps.length, 1);
  assert.equal(swaps[0].index, 0);
  assert.deepEqual(swaps[0].expected, done.records[0].after);
  assert.deepEqual(swaps[0].next, done.records[0].before);

  // Line 1 was split into two new timestamp ranges -> treated as gone.
  const split = [line(1, "chào", { end: 1.5 }), line(1.5, "Peter", { end: 2 })];
  const afterSplit = undoSwaps(done, split);
  assert.equal(afterSplit.gone, 2);
  assert.equal(afterSplit.swaps.length, 0);
});

test("remapSwaps moves swap indices when earlier lines were removed and counts deleted targets", () => {
  const shown = [line(0, "a"), line(1, "Pete")];
  const hits = findHits(shown, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  const swaps = swapsFor(shown, hits, "Peter");
  const moved = remapSwaps(shown, swaps, [line(1, "Pete")]);
  assert.equal(moved.gone, 0);
  assert.equal(moved.swaps[0].index, 0);

  const deleted = remapSwaps(shown, swaps, [line(0, "a")]);
  assert.equal(deleted.gone, 1);
  assert.equal(deleted.swaps.length, 0);
});

test("hitContext clips long lines around the match", () => {
  const text = `${"a".repeat(50)}Pete${"b".repeat(50)}`;
  const ctx = hitContext(text, 50, 4, 10);
  assert.equal(ctx.cutBefore, true);
  assert.equal(ctx.cutAfter, true);
  assert.equal(ctx.before.length, 10);
  assert.equal(ctx.after.length, 10);
});

test("single-hit replace followed by undo keeps previously unchecked hit disabled", () => {
  const beforeLines = [line(0, "Pete và Pete")];
  const beforeHits = findHits(beforeLines, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  // User unchecks the second hit before replacing the first hit.
  const choices = toggleHitChoice(beforeHits[1], new Map());
  assert.deepEqual(beforeHits.map((h) => isHitEnabled(h, choices)), [true, false]);

  const afterLines = [line(0, "Peter và Pete", { edited: true })];
  const afterHits = findHits(afterLines, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  const nextChoices = remapChoicesAfterSingle(beforeHits, beforeHits[0], afterHits, choices, "Peter");
  assert.equal(isHitEnabled(afterHits[1], nextChoices), false);

  // User clicks Undo -> line reverts to "Pete và Pete", second hit must still be off.
  const undoneHits = findHits(beforeLines, "Pete", { in: "vi", matchCase: true, replacement: "Peter" });
  assert.equal(isHitEnabled(undoneHits[0], nextChoices), true);
  assert.equal(isHitEnabled(undoneHits[1], nextChoices), false);
});

test("unchecking a Pete hit then typing Tom replacement keeps it unchecked", () => {
  const lines = [line(0, "Pete gặp Pete")];
  const initialHits = findHits(lines, "Pete", { in: "vi", matchCase: true, replacement: "" });
  let choices = toggleHitChoice(initialHits[0], new Map());
  assert.deepEqual(initialHits.map((h) => isHitEnabled(h, choices)), [false, true]);

  // Typing "Tom" does not contain "Pete", so likely stays true, yet manual off must persist.
  choices = choicesAfterReplacementChange(choices);
  const afterHits = findHits(lines, "Pete", { in: "vi", matchCase: true, replacement: "Tom" });
  assert.deepEqual(afterHits.map((h) => h.likely), [true, true]);
  assert.deepEqual(afterHits.map((h) => isHitEnabled(h, choices)), [false, true]);
  assert.equal(swapsFor(lines, afterHits.filter((h) => isHitEnabled(h, choices)), "Tom")[0].next.vi, "Pete gặp Tom");
});

test("replacing first word with empty string preserves unchecked status of later hit after trim", () => {
  const beforeLines = [line(0, "Pete gặp Pete")];
  const beforeHits = findHits(beforeLines, "Pete", { in: "vi", matchCase: true, replacement: "" });
  const choices = toggleHitChoice(beforeHits[1], new Map());
  assert.deepEqual(beforeHits.map((h) => isHitEnabled(h, choices)), [true, false]);

  const swapped = swapsFor(beforeLines, [beforeHits[0]], "");
  assert.equal(swapped[0].next.vi, "gặp Pete");
  const afterLines = [line(0, swapped[0].next.vi, { edited: true })];
  const afterHits = findHits(afterLines, "Pete", { in: "vi", matchCase: true, replacement: "" });
  assert.equal(afterHits.length, 1);
  assert.equal(afterHits[0].start, 4);

  const nextChoices = remapChoicesAfterSingle(beforeHits, beforeHits[0], afterHits, choices, "");
  assert.equal(isHitEnabled(afterHits[0], nextChoices), false);
});

test("replacing one hit preserves prior state when a neighboring hit flips its auto-off likely flag", () => {
  // Direction 1: neighboring hit flips from likely=false to likely=true -> must stay off.
  const pairBefore = [line(0, "anan")];
  const pairHitsBefore = findHits(pairBefore, "an", { in: "vi", matchCase: true, replacement: "anan" });
  assert.deepEqual(pairHitsBefore.map((h) => h.likely), [false, false]);
  const pairAfter = [line(0, "ananan", { edited: true })];
  const pairHitsAfter = findHits(pairAfter, "an", { in: "vi", matchCase: true, replacement: "anan" });
  // Non-overlapping matchAll("anan") covers [0,4), leaving the trailing "an" at index 4 as likely=true.
  assert.equal(pairHitsAfter[2].start, 4);
  assert.equal(pairHitsAfter[2].likely, true);
  const pairChoices = remapChoicesAfterSingle(pairHitsBefore, pairHitsBefore[0], pairHitsAfter, new Map(), "anan");
  assert.equal(isHitEnabled(pairHitsAfter[2], pairChoices), false);

  // Direction 2: neighboring hit flips from likely=true to likely=false -> must stay on.
  const tripleBefore = [line(0, "xxx")];
  const tripleHitsBefore = findHits(tripleBefore, "x", { in: "vi", matchCase: true, replacement: "xx" });
  assert.deepEqual(tripleHitsBefore.map((h) => h.likely), [false, false, true]);
  const tripleAfter = [line(0, "xxxx", { edited: true })];
  const tripleHitsAfter = findHits(tripleAfter, "x", { in: "vi", matchCase: true, replacement: "xx" });
  assert.equal(tripleHitsAfter[3].start, 3);
  assert.equal(tripleHitsAfter[3].likely, false);
  const tripleChoices = remapChoicesAfterSingle(tripleHitsBefore, tripleHitsBefore[0], tripleHitsAfter, new Map(), "xx");
  assert.equal(isHitEnabled(tripleHitsAfter[3], tripleChoices), true);
});

test("clampSearchText and willExceedSearchLimit cap Find/Replace inputs at 1000 chars and flag truncation", () => {
  assert.equal(MAX_SEARCH_LENGTH, 1000);
  assert.deepEqual(clampSearchText("abc"), { text: "abc", truncated: false });
  assert.deepEqual(clampSearchText("a".repeat(1000)), { text: "a".repeat(1000), truncated: false });

  const long = clampSearchText("a".repeat(40_000));
  assert.equal(long.text.length, 1000);
  assert.equal(long.truncated, true);

  // Do not cut a UTF-16 surrogate pair in half at index 999.
  const emojiEdge = clampSearchText(`${"a".repeat(999)}😀`);
  assert.equal(emojiEdge.text.length, 999);
  assert.equal(emojiEdge.truncated, true);

  assert.equal(willExceedSearchLimit("a".repeat(995), 995, 995, "123456"), true);
  assert.equal(willExceedSearchLimit("a".repeat(995), 990, 995, "1234567890"), false);
  assert.equal(willExceedSearchLimit("a".repeat(1000), 1000, 1000, "x"), true);
  assert.equal(willExceedSearchLimit("a".repeat(1000), 999, 1000, "x"), false);
  // Single-line inputs collapse internal line breaks to spaces (stripping trailing breaks), so 600 lines of "a\r\n" = 1199 chars.
  assert.equal(willExceedSearchLimit("", 0, 0, "a\r\n".repeat(600)), true);
  assert.equal(willExceedSearchLimit("", 0, 0, `${"x".repeat(25)}\n`.repeat(40)), true);
  assert.equal(willExceedSearchLimit("", 0, 0, "a\n".repeat(500)), false);
  assert.equal(willExceedSearchLimit("", 0, 0, "a\n".repeat(1001)), true);
});

test("isReplaceStale detects deferred input lag before applying replacements", () => {
  assert.equal(isReplaceStale("Pete", "Pete", "Peter", "Peter"), false);
  assert.equal(isReplaceStale("Peter", "Pete", "Tom", "Tom"), true);
  assert.equal(isReplaceStale("Pete", "Pete", "Peter", "Pete"), true);
});

test("punctuation-only result after replace warns like empty line when reading aloud, matching Rust read_lines.rs", () => {
  const punct = [line(0, "Pete.")];
  const punctHits = findHits(punct, "Pete", { in: "vi", matchCase: true, replacement: "" });
  assert.equal(emptiesLine(punct[0], punctHits, "", true), true);
  assert.equal(unreadableReason(punct[0], punctHits, "", true), "unreadable");
  // In Vietsub mode (readAloud = false), Rust subtitles.rs only skips trimmed-empty lines, not ".".
  assert.equal(emptiesLine(punct[0], punctHits, "", false), false);
  assert.equal(unreadableReason(punct[0], punctHits, "", false), null);

  // Replacing with punctuation-only text also leaves nothing pronounceable when reading aloud.
  const word = [line(0, "Pete")];
  const wordHits = findHits(word, "Pete", { in: "vi", matchCase: true, replacement: "..." });
  assert.equal(emptiesLine(word[0], wordHits, "...", true), true);
  assert.equal(unreadableReason(word[0], wordHits, "...", true), "unreadable");
  assert.equal(unreadableReason(word[0], wordHits, "", false), "empty");

  // Digits and Vietnamese letters remain pronounceable.
  const withDigit = [line(0, "Pete 123")];
  const digitHits = findHits(withDigit, "Pete", { in: "vi", matchCase: true, replacement: "" });
  assert.equal(unreadableReason(withDigit[0], digitHits, "", true), null);

  // Shortened line whose full translation becomes punctuation-only warns and clears spoken so UI matches Rust.
  const shortened = [line(0, "Pete.", { spoken: "Chào bạn" })];
  const fullHits = findHits(shortened, "Pete", { in: "vi", matchCase: true, replacement: "" });
  assert.equal(unreadableReason(shortened[0], fullHits, "", true), "unreadable");
  assert.deepEqual(swapsFor(shortened, fullHits, "")[0].next, { vi: ".", spoken: null, edited: true });

  // Shortened line where only `spoken` becomes punctuation-only falls back to readable `vi`.
  const shortOnly = [line(0, "Xin chào bạn", { spoken: "Pete." })];
  const shortHits = findHits(shortOnly, "Pete", { in: "vi", matchCase: true, replacement: "" });
  assert.equal(unreadableReason(shortOnly[0], shortHits, "", true), null);
});

test("previewReplacement shortens long replacement previews with an ellipsis without splitting surrogate pairs", () => {
  assert.equal(MAX_PREVIEW_REPLACEMENT, 60);
  assert.equal(previewReplacement("Peter Pan"), "Peter Pan");
  assert.equal(previewReplacement("a".repeat(60)), "a".repeat(60));
  assert.equal(previewReplacement("a".repeat(1000)), `${"a".repeat(60)}…`);
  assert.equal(previewReplacement(`${"a".repeat(59)}😀tail`), `${"a".repeat(59)}…`);
});

test("nextSearchText preserves trailing text during IME composition and clamps once composition ends", () => {
  const midComposition = `tiê${"a".repeat(995)}END`;
  assert.equal(midComposition.length, 1001);
  // While composing, keep the full value so trailing characters are not dropped, while still flagging overflow.
  assert.deepEqual(nextSearchText(midComposition, true), { text: midComposition, truncated: true });
  assert.deepEqual(nextSearchText("tiê", true), { text: "tiê", truncated: false });
  // Outside composition, clamp to MAX_SEARCH_LENGTH.
  const settled = nextSearchText(midComposition, false);
  assert.equal(settled.text.length, MAX_SEARCH_LENGTH);
  assert.equal(settled.truncated, true);
});

test("remapChoicesAfterSingle clears leftover choices after replace, undo, re-enable, replacement edit, and replace again", () => {
  const beforeLines = [line(0, "Pete và Pete")];
  const afterLines = [line(0, "Tom và Pete", { edited: true })];
  const beforeHits = findHits(beforeLines, "Pete", { in: "vi", matchCase: true, replacement: "Tom" });
  const afterHits = findHits(afterLines, "Pete", { in: "vi", matchCase: true, replacement: "Tom" });

  // Uncheck hit 2, replace hit 1 (records false on the post-replace key), then undo back to beforeLines.
  let choices = toggleHitChoice(beforeHits[1], new Map());
  choices = remapChoicesAfterSingle(beforeHits, beforeHits[0], afterHits, choices, "Tom");
  assert.equal(isHitEnabled(afterHits[0], choices), false);

  // Re-enable hit 2 on the undone line, then edit replacement ("Tomx" -> "Tom") which drops explicit `true` overrides.
  choices = toggleHitChoice(beforeHits[1], choices);
  assert.equal(isHitEnabled(beforeHits[1], choices), true);
  choices = choicesAfterReplacementChange(choices);
  assert.equal(isHitEnabled(beforeHits[1], choices), true);

  // Replace hit 1 again: leftover `false` on the post-replace key must be cleared so hit 2 stays enabled.
  choices = remapChoicesAfterSingle(beforeHits, beforeHits[0], afterHits, choices, "Tom");
  assert.equal(isHitEnabled(afterHits[0], choices), true);
});
