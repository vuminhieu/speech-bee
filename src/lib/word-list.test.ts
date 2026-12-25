import assert from "node:assert/strict";
import { test } from "node:test";
import { findWords, takenBy, type Word } from "./word-list.ts";

const word = (id: string, written: string, spoken: string): Word => ({ id, written, spoken, english: false, enabled: true, builtIn: false, changed: false });
const words = [word("1", "Đắk Lắk", "đắc lắc"), word("2", "ChatGPT, chatgpt", "chát di pi ti"), word("3", "USD", "đô la Mỹ")];
const found = (search: string) => findWords(words, search).map(({ id }) => id);

test("words are found by either side, without accents or capitals", () => {
  assert.deepEqual(found(""), ["1", "2", "3"]);
  assert.deepEqual(found("  dak "), ["1"]);
  assert.deepEqual(found("DO LA"), ["3"]);
  assert.deepEqual(found("gpt"), ["2"]);
  assert.deepEqual(found("zalo"), []);
});

test("the line that already has a spelling is found", () => {
  assert.equal(takenBy(words, "Zalo, chatgpt", null)?.id, "2");
  assert.equal(takenBy(words, "chatgpt", "2"), undefined);
  // Capitals count, as they do when a text is read.
  assert.equal(takenBy(words, "usd", null), undefined);
});
