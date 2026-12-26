import assert from "node:assert/strict";
import { test } from "node:test";
import { USUAL_LOOK } from "./dub-look.ts";
import { describeSubtitleFile, describeSubtitles, describeTranslation, describeVoiceChoice } from "./dub-summary.ts";

test("subtitles are told with their look only when it is used", () => {
  assert.equal(describeSubtitles({ burnSubtitles: true, look: USUAL_LOOK }), "In vào hình, chữ vừa, trắng, viền đen");
  assert.equal(describeSubtitles({ burnSubtitles: false, look: USUAL_LOOK }), "Lớp rời, bật tắt được khi xem");
});

test("the voice is told with what is left of the original", () => {
  const voices = [{ id: "a", name: "Hải Đăng" }];
  assert.equal(describeVoiceChoice({ voice: "a", originalVoice: "quiet" }, voices), "Hải Đăng, lời gốc vừa");
  assert.equal(describeVoiceChoice({ voice: "gone", originalVoice: "removed" }, voices), "Chưa chọn giọng, bỏ hẳn lời gốc");
});

test("empty rows are not counted as names", () => {
  const names = [{ name: "Dyle", heard: "Dial" }, { name: " ", heard: "" }];
  assert.equal(describeTranslation({ kind: "film", names, notes: " " }), "Phim, 1 tên riêng");
  assert.equal(describeTranslation({ kind: "talk", names: [], notes: "xưng em" }), "Thuyết trình, chưa có tên riêng, có ghi chú");
});

test("a file that is still missing is told", () => {
  assert.equal(describeSubtitleFile(null, false), "Không có, máy tự nghe");
  assert.equal(describeSubtitleFile({ path: null, vietnamese: true }, false), "Tiếng Việt, chưa chọn tệp");
  assert.equal(describeSubtitleFile({ path: "D:\\phim\\a.srt", vietnamese: false }, false), "Tiếng gốc, a.srt");
  assert.match(describeSubtitleFile({ path: null, vietnamese: false }, true), /cùng tên/);
});
