import assert from "node:assert/strict";
import { test } from "node:test";
import { keptText, trashedText } from "./deleted-text.ts";

test("every file is named with what became of it", () => {
  assert.equal(trashedText({ trashed: ["D:\\a.mp4", "D:\\a.srt"] }), "Đã chuyển vào Thùng rác: “a.mp4”, “a.srt”.");
  assert.equal(trashedText({ trashed: [] }), "");
  assert.equal(keptText({ kept: [{ path: "E:\\b.mp4", reason: "ổ này không có Thùng rác" }] }), "“b.mp4” vẫn còn: ổ này không có Thùng rác.");
});
