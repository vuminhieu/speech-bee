import assert from "node:assert/strict";
import { test } from "node:test";
import { chosen, forEach, isLocked, keyOf, listed, type StorageItem, sum } from "./storage-items.ts";

const item = (kind: StorageItem["kind"], id: string, bytes: number, createdAt: number, freeableBytes = 0): StorageItem => ({
  kind, id, bytes, createdAt, freeableBytes, name: id, problem: null,
});
const items = [item("reading", "a", 5, 30), item("transcript", "b", 1, 20), item("dubbing", "c", 90, 10, 70), item("reading", "d", 8, 40)];
const ids = (list: StorageItem[]) => list.map(({ id }) => id).join("");

test("the list is filtered and sorted", () => {
  assert.equal(ids(listed(items, "all", "largest")), "cdab");
  assert.equal(ids(listed(items, "all", "oldest")), "cbad");
  assert.equal(ids(listed(items, "reading", "largest")), "da");
  assert.equal(ids(items), "abcd");
});

test("sizes add up", () => {
  assert.deepEqual([sum(items), sum(items, "freeableBytes"), sum([])], [104, 70, 0]);
});

test("what the filter hides is not deleted", () => {
  const all = new Set(items.map(keyOf));
  assert.equal(ids(chosen(listed(items, "all", "largest"), all, null)), "cdab");
  assert.equal(ids(chosen(listed(items, "transcript", "largest"), all, null)), "b");
});

test("only the dubbing that is being made is locked", () => {
  const more = [...items, item("dubbing", "e", 3, 50), item("reading", "e", 3, 50)];
  assert.deepEqual(more.map((item) => isLocked(item, "e")), [false, false, false, false, true, false]);
  assert.equal(ids(chosen(more, new Set(more.map(keyOf)), "e")), "abcde");
  assert.ok(more.every((item) => !isLocked(item, null)));
});

test("one failure does not stop the others", async () => {
  const done: string[] = [];
  const failed = await forEach(items, async ({ id }) => {
    if (id === "b") throw new Error("in use");
    done.push(id);
  });
  assert.equal(done.join(""), "acd");
  assert.equal(failed[0]?.item.id, "b");
});
