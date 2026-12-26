import assert from "node:assert/strict";
import test from "node:test";
import { isSubtitleFile, skippedText, videosBeside } from "./dub-drop.ts";

test("files of subtitles are known by their ending", () => {
  assert.deepEqual(["a.srt", "a.VTT", "a.mp4", "srt"].map(isSubtitleFile), [true, true, false, false]);
});

test("the video of a subtitle file has its name, with or without the language", () => {
  assert.deepEqual(videosBeside("D:\\Phim 1.5\\Tập 1.vi.srt", ["mp4", "mkv"]), ["D:\\Phim 1.5\\Tập 1.vi.mp4", "D:\\Phim 1.5\\Tập 1.vi.mkv", "D:\\Phim 1.5\\Tập 1.mp4", "D:\\Phim 1.5\\Tập 1.mkv"]);
  // The dot of the folder is not one of the name.
  assert.deepEqual(videosBeside("D:\\Phim 1.5\\Tập 1.srt", ["mp4"]), ["D:\\Phim 1.5\\Tập 1.mp4"]);
});

test("what was left out is named, but not all of it", () => {
  assert.match(skippedText(["D:\\a\\Tập 3.avi", "D:\\a\\Phần 2"]), /^Đã bỏ qua Tập 3\.avi, Phần 2\. /);
  assert.match(skippedText(["1.avi", "2.avi", "3.avi", "4.avi", "5.avi"]), /3\.avi và 2 mục khác/);
});
