import assert from "node:assert/strict";
import { test } from "node:test";
import { addressHits, addressParts, addressWords, changeAddress, undoAddress, type AddressChange } from "./dub-address.ts";

const line = (vi: string, more = {}) => ({ start: 0, end: 1, en: "a", vi, oddWord: null, heard: null, onScreen: null, spoken: null, edited: false, skip: false, voice: null, emotion: "usual" as const, placed: null, ...more });

/** What the lines become when the user agrees to what is proposed. */
function changed(texts: string[], ...changes: AddressChange[]): string[] {
  const lines = texts.map((text) => line(text));
  const hits = addressHits(lines, new Set(texts.keys()), changes).filter((hit) => hit.likely);
  const done = changeAddress(lines, hits);
  return lines.map(({ vi }, index) => done.find((change) => change.index === index)?.vi ?? vi);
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
  assert.deepEqual(changeAddress(lines, hits), [{ index: 0, vi: "Của chú ấy." }]);
});

test("only picked lines change, by what is read for them", () => {
  const lines = [line("Ông đi."), line("Ông ở lại đây nhé.", { spoken: "Ông ở lại." }), line(""), line("Ông thôi.", { skip: true })];
  const hits = addressHits(lines, new Set([3, 1, 2, 9]), [["ông", "chú"]]);
  assert.deepEqual(changeAddress(lines, hits), [{ index: 1, vi: "Chú ở lại." }, { index: 3, vi: "Chú thôi." }]);
});

test("the words to choose from are counted", () => {
  const lines = [line("Ông ấy bảo ông đưa tôi. Ông nghe chưa?"), line("Anh đi nhé.")];
  assert.deepEqual(addressWords(lines, new Set([0])), [{ word: "ông", count: 2 }, { word: "tôi", count: 1 }]);
  assert.deepEqual(addressWords(lines, new Set()), []);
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

test("undo keeps what the user wrote since", () => {
  const before = [line("Ông đi."), line("Ông ở lại đây.", { spoken: "Ông ở lại." })];
  const done = [{ index: 0, vi: "Chú đi." }, { index: 1, vi: "Chú ở lại." }];
  assert.deepEqual(undoAddress(before, done, [line("Chú đi."), line("Chú ở lại.")]), [{ index: 0, vi: "Ông đi." }, { index: 1, vi: "Ông ở lại." }]);
  assert.deepEqual(undoAddress(before, done, [line("Chú đi nhé."), line("Chú ở lại.", { start: 5 })]), []);
  // A line before them was deleted meanwhile.
  const later = (vi: string, start: number, more = {}) => line(vi, { start, end: start + 1, ...more });
  assert.deepEqual(undoAddress([later("TikTok", 0), later("Ông đi.", 1)], [{ index: 1, vi: "Chú đi." }], [later("Chú đi.", 1)]), [{ index: 0, vi: "Ông đi." }]);
});
