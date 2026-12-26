import assert from "node:assert/strict";
import { test } from "node:test";
import type { Voice } from "./api.ts";
import { describeBriefly, describeVoice, dubbingVoice, findVoices, groupedVoices, initials, neighbour, NO_FILTER, offeredVoices, shownVoice } from "./voice-list.ts";

const preset = (id: string, name: string, part: Partial<Voice> = {}): Voice => ({
  id,
  name,
  originalName: null,
  gender: "female",
  region: "Bắc",
  style: "tin_tuc",
  custom: false,
  favorite: false,
  hidden: false,
  ...part,
});
const own = preset("giong_kenh_cu", "Kênh cũ", { custom: true, gender: null, region: null, style: null });
const maiAnh = preset("mai_anh", "Mai Anh");
const haiDang = preset("hai_dang", "MC sáng", { originalName: "Hải Đăng", gender: "male", style: "tu_nhien", favorite: true });
const thaiSon = preset("thai_son", "Thái Sơn", { gender: "male", region: "Nam", style: "doc_truyen", hidden: true });
const all = [own, maiAnh, haiDang, thaiSon];
const ids = (voices: Voice[]) => voices.map((voice) => voice.id);

test("voices are found without accents, by their own and their given name", () => {
  const find = (search: string) => ids(findVoices(all, { ...NO_FILTER, search }));
  assert.deepEqual(find(" hai dang "), ["hai_dang"]);
  assert.deepEqual(find("mc s"), ["hai_dang"]);
  assert.deepEqual(find("KENH"), ["giong_kenh_cu"]);
  assert.deepEqual(find("thai"), []);
});

test("hidden voices are only in their own list", () => {
  assert.deepEqual(ids(findVoices(all, NO_FILTER)), ["giong_kenh_cu", "mai_anh", "hai_dang"]);
  assert.deepEqual(ids(findVoices(all, { ...NO_FILTER, scope: "hidden" })), ["thai_son"]);
  assert.deepEqual(ids(findVoices([{ ...thaiSon, favorite: true }], { ...NO_FILTER, scope: "favorite" })), []);
});

test("filters work together", () => {
  assert.deepEqual(ids(findVoices(all, { ...NO_FILTER, region: "Bắc", gender: "male", style: "tu_nhien" })), ["hai_dang"]);
  assert.deepEqual(ids(findVoices(all, { ...NO_FILTER, region: "Bắc", gender: "male", style: "tin_tuc" })), []);
  assert.deepEqual(ids(findVoices(all, { ...NO_FILTER, scope: "own" })), ["giong_kenh_cu"]);
});

test("favorites are offered first, and a hidden voice only while it is in use", () => {
  assert.deepEqual(ids(offeredVoices(all, undefined)), ["hai_dang", "giong_kenh_cu", "mai_anh"]);
  assert.deepEqual(ids(offeredVoices(all, "thai_son")), ["hai_dang", "giong_kenh_cu", "mai_anh", "thai_son"]);
});

test("each voice is in one group, and empty groups are left out", () => {
  const groups = groupedVoices([...all, { ...own, id: "giong_2", favorite: true }], undefined).map((group) => [group.label, ids(group.voices)]);
  assert.deepEqual(groups, [["Yêu thích", ["hai_dang", "giong_2"]], ["Của tôi", ["giong_kenh_cu"]], ["Có sẵn", ["mai_anh"]]]);
  assert.deepEqual(groupedVoices([maiAnh], undefined).map((group) => group.label), ["Có sẵn"]);
});

test("a dubbing starts with the chosen voice, then the usual one, then the one for reading", () => {
  assert.equal(dubbingVoice(all, "thai_son", maiAnh), thaiSon);
  assert.equal(dubbingVoice(all, null, maiAnh), own);
  assert.equal(dubbingVoice(all, "deleted", maiAnh), own);
  assert.equal(dubbingVoice([maiAnh], "deleted", maiAnh), maiAnh);
  assert.equal(dubbingVoice([], null, undefined), undefined);
});

test("only what is known about a voice is said", () => {
  assert.equal(describeVoice(maiAnh), "Giọng nữ, miền Bắc, tin tức");
  assert.equal(describeVoice({ ...maiAnh, gender: null, region: null, style: null }), "Giọng có sẵn");
  assert.equal(describeVoice(own), "Giọng của tôi");
});

test("the details show the voice looked at while it is in the list", () => {
  assert.equal(shownVoice(all, "hai_dang", "mai_anh"), haiDang);
  assert.equal(shownVoice([own, maiAnh], "hai_dang", "mai_anh"), maiAnh);
  assert.equal(shownVoice([own, haiDang], null, "mai_anh"), own);
  assert.equal(shownVoice([], "hai_dang", "mai_anh"), undefined);
});

test("the next voice takes the place of one that goes away", () => {
  assert.equal(neighbour(all, "mai_anh"), haiDang);
  assert.equal(neighbour(all, "thai_son"), haiDang);
  assert.equal(neighbour([own], own.id), undefined);
  assert.equal(neighbour(all, "gone"), undefined);
});

test("tight places leave out what goes without saying", () => {
  assert.equal(describeBriefly(maiAnh), "Nữ, miền Bắc, tin tức");
  assert.equal(describeBriefly(preset("x", "X", { gender: null, region: null, style: null })), "Có sẵn");
});

test("a voice is marked with the first letters of its first and last word", () => {
  assert.deepEqual(["Hải Đăng", "Thiền Tâm Đức", "adam", " Kênh  cũ ", "a\u0301nh", ""].map(initials), ["HĐ", "TĐ", "A", "KC", "Á", ""]);
});
