import assert from "node:assert/strict";
import { test } from "node:test";
import { cellsPerRow } from "./honeycomb.ts";

test("the usual pane has four voices in a row, a wider one more", () => {
  assert.deepEqual([20, 25, 30, 36].map(cellsPerRow), [3, 4, 5, 6]);
});

test("the moved rows fit as well", () => {
  for (let pane = 16; pane < 40; pane += 0.1) {
    const cells = cellsPerRow(pane);
    if (cells > 2) assert.ok(cells * 4.75 - 0.25 + 2.375 <= pane - 3.2 + 1e-9, `${cells} in ${pane}`);
  }
});

test("a very narrow pane still shows voices", () => assert.equal(cellsPerRow(5), 2));
