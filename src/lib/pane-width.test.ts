import assert from "node:assert/strict";
import { test } from "node:test";
import { draggedPane, isPaneWidth, PANE, paneAfterKey } from "./pane-width.ts";

test("dragging the edge to the left widens the pane, at every text size", () => {
  assert.equal(draggedPane(22, -32, 16), 24);
  assert.equal(draggedPane(24, 36, 18), 22);
  assert.equal(draggedPane(24, 30, 15), 22);
});

test("the pane stays within its limits", () => {
  assert.equal(draggedPane(22, 5000, 16), PANE.min);
  assert.equal(draggedPane(22, -5000, 16), PANE.max);
  assert.equal(paneAfterKey(PANE.max, "ArrowLeft"), PANE.max);
  assert.equal(paneAfterKey(PANE.min, "ArrowRight"), PANE.min);
});

test("keys move the edge the way they point", () => {
  assert.equal(paneAfterKey(22, "ArrowLeft"), 23);
  assert.equal(paneAfterKey(22, "ArrowRight"), 21);
  assert.equal(paneAfterKey(22, "Home"), PANE.min);
  assert.equal(paneAfterKey(22, "End"), PANE.max);
  assert.equal(paneAfterKey(22, "Tab"), null);
});

test("nonsense that was saved is not a width", () => {
  for (const value of [null, "22", Number.NaN, 3, 900]) assert.equal(isPaneWidth()(value), false);
  assert.equal(isPaneWidth()(PANE.usual), true);
});

test("a pane can have a size of its own, in percent of the screen", () => {
  const half = { unit: "%" as const, usual: 48, min: 35, max: 60 };
  assert.equal(draggedPane(48, -120, 12, half), 58);
  assert.equal(draggedPane(48, 9000, 12, half), 35);
  assert.equal(paneAfterKey(60, "ArrowLeft", half), 60);
  assert.equal(isPaneWidth(half)(22.5), false);
});
