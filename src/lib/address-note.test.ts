import assert from "node:assert/strict";
import { test } from "node:test";
import { addressNote, withAddress } from "./address-note.ts";

const seller = { speaker: "Người bán", listener: "Khách", call: "ngài", self: "em" };
const NOTE = 'Người bán nói với Khách: gọi Khách là "ngài", tự xưng "em".';

test("the sentence says who calls whom what", () => {
  assert.equal(addressNote(seller), NOTE);
  assert.equal(addressNote({ ...seller, self: " " }), 'Người bán nói với Khách: gọi Khách là "ngài".');
  assert.equal(addressNote({ speaker: ' Lan  "Nhỏ" ', listener: "Nam\n", call: "“anh”", self: "" }), 'Lan Nhỏ nói với Nam: gọi Nam là "anh".');
});

test("nothing is written while something is missing", () => {
  for (const part of ["speaker", "listener", "call"]) {
    assert.equal(addressNote({ ...seller, [part]: '"' }), null);
    assert.equal(withAddress("cũ", { ...seller, [part]: "" }), "cũ");
  }
});

test("it is added below what is there", () => {
  assert.equal(withAddress("", seller), NOTE);
  assert.equal(withAddress("Phim cổ trang.\n\n", seller), `Phim cổ trang.\n${NOTE}`);
});

test("the same two people are only described once", () => {
  const notes = `Trước.\n${NOTE.normalize("NFD")}\nSau.\n${NOTE}`;
  assert.equal(withAddress(notes, { ...seller, speaker: "người bán", call: "ông", self: "" }), 'Trước.\nngười bán nói với Khách: gọi Khách là "ông".\nSau.');
  // The other way round, and somebody whose name only begins the same, are others.
  const back = { speaker: "Khách", listener: "Người bán", call: "chú", self: "" };
  assert.equal(withAddress(NOTE, back).split("\n").length, 2);
  assert.equal(withAddress(NOTE, { ...seller, listener: "Khách quen" }).split("\n").length, 2);
});
