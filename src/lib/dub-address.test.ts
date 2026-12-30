import assert from "node:assert/strict";
import { test } from "node:test";
import { addressHits, addressParts, addressWords, changeAddress, undoAddress, type AddressChange } from "./dub-address.ts";
import type { DoneReplace } from "./dub-find.ts";

const line = (vi: string, more = {}) => ({ start: 0, end: 1, en: "a", vi, oddWord: null, heard: null, onScreen: null, spoken: null, edited: false, skip: false, voice: null, emotion: "usual" as const, placed: null, ...more });

/** What the lines become when the user agrees to what is proposed. */
function changed(texts: string[], ...changes: AddressChange[]): string[] {
  const lines = texts.map((text) => line(text));
  const hits = addressHits(lines, new Set(texts.keys()), changes).filter((hit) => hit.likely);
  const done = changeAddress(lines, hits);
  return lines.map(({ vi }, index) => done.find((swap) => swap.index === index)?.next.vi ?? vi);
}

test("a customer calls the seller by another word", () => {
  // As the translator wrote them for a film.
  const texts = [
    "May mà ông không bán cho vị thương gia đó, mười mạng ông cũng đền không nổi.",
    "Về nói với thợ cả của ông ấy đi, bánh mài của ông ấy quá thô.",
    "Thế mà ở trong tiệm của ông lại được coi là hàng dỏm.",
    "Hừ, ông thấy hợp lý à?",
    "Nói mãi với ông ta cũng chẳng xiêu được, tôi nhất quyết không bán cho ông ta.",
  ];
  assert.deepEqual(changed(texts, ["ông", "chú"]), [
    "May mà chú không bán cho vị thương gia đó, mười mạng chú cũng đền không nổi.",
    texts[1],
    "Thế mà ở trong tiệm của chú lại được coi là hàng dỏm.",
    "Hừ, chú thấy hợp lý à?",
    texts[4],
  ]);
});

test("capital letters stay, and names are left alone", () => {
  assert.deepEqual(changed(["Anh là người Anh? Anh biết nước Anh à. “Anh ơi!” - Anh đây… ANH ĐI ĐI!"], ["anh", "cậu"]), ["Cậu là người Anh? Cậu biết nước Anh à. “Cậu ơi!” - Cậu đây… CẬU ĐI ĐI!"]);
  assert.deepEqual(changed(["Chào bà Lan, bà khỏe không?"], ["bà", "cô"]), ["Chào cô Lan, cô khỏe không?"]);
});

test("two words can change places", () => {
  assert.deepEqual(changed(["Anh yêu em, em biết không?"], ["anh", "em"], ["em", "anh"]), ["Em yêu anh, anh biết không?"]);
});

test("only whole words count, however the accents were typed", () => {
  assert.deepEqual(changed(["Thanh nhanh chân, tranh của anh."], ["anh", "ông"]), ["Thanh nhanh chân, tranh của ông."]);
  assert.deepEqual(changed(["Ông biết ông không?".normalize("NFD")], ["ông".normalize("NFD"), "chú"]), ["Chú biết chú không?"]);
  assert.deepEqual(changed(["ông (chủ) a.b axb"], ["a.b", "x"], ["", "y"]), ["ông (chủ) x axb"]);
});

test("groups and other people are only changed when the user wants it", () => {
  const texts = ["Chúng ta đi thôi, người ta đang chờ.", "Anh em trong nhà.", "Ông bà nội khỏe.", "Bạn bè tôi."];
  assert.deepEqual(changed(texts, ["ta", "x"], ["anh", "x"], ["em", "x"], ["ông", "x"], ["bà", "x"], ["bạn", "x"]), texts);
  const lines = [line("Của ông ấy.")];
  const hits = addressHits(lines, new Set([0]), [["ông", "chú"]]);
  assert.deepEqual(hits.map((hit) => hit.likely), [false]);
  assert.equal(changeAddress(lines, hits)[0].next.vi, "Của chú ấy.");
});

test("picked shortened lines update both shortened and full translations without losing full text", () => {
  const lines = [
    line("Ông đi."),
    line("Ông ở lại đây nhé.", { spoken: "Ông ở lại." }),
    line("Ông về nhà sớm đi nhé.", { spoken: "Về sớm đi." }),
    line("Về nhà đi.", { spoken: "Ông về đi." }),
    line(""),
    line("Ông thôi.", { skip: true }),
  ];
  const hits = addressHits(lines, new Set([5, 1, 2, 3, 4, 9]), [["ông", "chú"]]);
  const swaps = changeAddress(lines, hits);
  assert.deepEqual(
    swaps.map((s) => ({ index: s.index, expected: s.expected, next: s.next })),
    [
      {
        index: 1,
        expected: { vi: "Ông ở lại đây nhé.", spoken: "Ông ở lại.", edited: false },
        next: { vi: "Chú ở lại đây nhé.", spoken: "Chú ở lại.", edited: true },
      },
      {
        index: 2,
        expected: { vi: "Ông về nhà sớm đi nhé.", spoken: "Về sớm đi.", edited: false },
        next: { vi: "Chú về nhà sớm đi nhé.", spoken: "Về sớm đi.", edited: true },
      },
      {
        index: 3,
        expected: { vi: "Về nhà đi.", spoken: "Ông về đi.", edited: false },
        next: { vi: "Về nhà đi.", spoken: "Chú về đi.", edited: true },
      },
      {
        index: 5,
        expected: { vi: "Ông thôi.", spoken: null, edited: false },
        next: { vi: "Chú thôi.", spoken: null, edited: true },
      },
    ],
  );
});

test("the words to choose from are counted", () => {
  const lines = [line("Ông ấy bảo ông đưa tôi. Ông nghe chưa?"), line("Anh đi nhé.")];
  assert.deepEqual(addressWords(lines, new Set([0])), [{ word: "ông", count: 2 }, { word: "tôi", count: 1 }]);
  assert.deepEqual(addressWords(lines, new Set()), []);
  // A shortened line does not double-count pronouns present in both `vi` and `spoken`.
  const shortened = [line("Ông ở lại đây nhé.", { spoken: "Ông ở lại." })];
  assert.deepEqual(addressWords(shortened, new Set([0])), [{ word: "ông", count: 1 }]);
});

test("a line is cut at the words", () => {
  const lines = [line("Hừ, ông thấy ông à?")];
  const hits = addressHits(lines, new Set([0]), [["ông", "chú"]]);
  assert.deepEqual(addressParts(lines[0], hits), ["Hừ, ", hits[0], " thấy ", hits[1], " à?"]);
});

test("a line that changed meanwhile is not touched", () => {
  const hits = addressHits([line("Ông đi.")], new Set([0]), [["ông", "chú"]]);
  assert.deepEqual(changeAddress([line("Mời ông đi.")], hits), []);
});

test("undo restores both full and shortened translations and tracks shifted or deleted lines", () => {
  const later = (vi: string, start: number, more = {}) => line(vi, { start, end: start + 1, ...more });
  const afterLines = [
    later("TikTok", 0),
    later("Chú đi.", 1, { edited: true }),
    later("Chú ở lại đây.", 2, { spoken: "Chú ở lại.", edited: true }),
  ];
  const done: DoneReplace = {
    lines: afterLines,
    records: [
      {
        index: 1,
        start: 1,
        end: 2,
        before: { vi: "Ông đi.", spoken: null, edited: false },
        after: { vi: "Chú đi.", spoken: null, edited: true },
      },
      {
        index: 2,
        start: 2,
        end: 3,
        before: { vi: "Ông ở lại đây.", spoken: "Ông ở lại.", edited: false },
        after: { vi: "Chú ở lại đây.", spoken: "Chú ở lại.", edited: true },
      },
    ],
  };

  // Full undo preserves both `vi`, `spoken`, and original `edited: false`.
  const exact = undoAddress(done, afterLines);
  assert.equal(exact.gone, 0);
  assert.deepEqual(exact.swaps.map((s) => ({ index: s.index, next: s.next })), [
    { index: 1, next: { vi: "Ông đi.", spoken: null, edited: false } },
    { index: 2, next: { vi: "Ông ở lại đây.", spoken: "Ông ở lại.", edited: false } },
  ]);

  // Line 0 was deleted meanwhile -> indices shift down by 1.
  const shifted = undoAddress(done, [afterLines[1], afterLines[2]]);
  assert.equal(shifted.gone, 0);
  assert.deepEqual(shifted.swaps.map((s) => s.index), [0, 1]);

  // Line 2 was deleted -> counted in `gone`.
  const missing = undoAddress(done, [afterLines[0], afterLines[1]]);
  assert.equal(missing.gone, 1);
  assert.equal(missing.swaps.length, 1);
});
