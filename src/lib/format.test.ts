import assert from "node:assert/strict";
import { test } from "node:test";
import { baseName, fileName, fileSize, percent, safeFileName, shortTime } from "./format.ts";

test("only finished work shows 100 percent", () => {
  assert.deepEqual([0, 0.429, 0.999, 1].map(percent), [0, 42, 99, 100]);
});

test("a file name keeps its extension and dots", () => {
  assert.equal(fileName("D:\\Phim\\a 1.5 (tiếng Việt).mp4"), "a 1.5 (tiếng Việt).mp4");
  assert.equal(baseName("/phim/a 1.5.mkv"), "a 1.5");
});

test("older times show their day", () => {
  const now = new Date(2026, 11, 24, 23, 30);
  assert.equal(shortTime(new Date(2026, 11, 24, 8, 5).getTime(), now), "08:05");
  assert.equal(shortTime(new Date(2026, 11, 23, 23, 45).getTime(), now), "23/12 23:45");
  assert.equal(shortTime(new Date(2025, 11, 24, 8, 5).getTime(), now), "24/12/2025");
});

test("sizes have a fitting unit", () => {
  assert.deepEqual([12, 2100, 12_921_389, 6_210_000_000].map(fileSize), ["1 KB", "2 KB", "12 MB", "5,8 GB"]);
});

test("names of the user become file names", () => {
  assert.equal(safeFileName(' Họp 24/12: "chốt" kế hoạch? '), "Họp 24 12 chốt kế hoạch");
});
