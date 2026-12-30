import assert from "node:assert/strict";
import { test } from "node:test";
import { USUAL_LOOK } from "./dub-look.ts";
import { describeStartChoice, describeSubtitles, describeTranslation, describeVoiceChoice, describeWords } from "./dub-summary.ts";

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

test("words source and start summary match the selected choice", () => {
  assert.equal(describeWords("listen", null, false), "Nghe từ video");
  assert.equal(describeWords("video", null, false), "Phụ đề trong video");
  assert.equal(describeWords("sourceFile", null, false), "Tệp tiếng gốc");
  assert.equal(describeWords("sourceFile", "D:\\phim\\a.srt", false), "Tệp tiếng gốc (a.srt)");
  assert.equal(describeWords("sourceFile", null, true), "Tệp tiếng gốc (cùng tên video)");
  assert.equal(describeWords("vietnameseFile", "D:\\phim\\a.vi.srt", false), "Tệp tiếng Việt (a.vi.srt)");
  assert.equal(describeWords("vietnameseFile", null, true), "Tệp tiếng Việt (cùng tên video)");
  assert.equal(describeStartChoice("chinese", "listen", null, false), "Tiếng Trung · Nghe từ video");
  assert.equal(describeStartChoice("english", "sourceFile", "D:\\phim\\ep1.srt", false), "Tiếng Anh · Tệp tiếng gốc (ep1.srt)");
  assert.equal(describeStartChoice("japanese", null, null, false), "Tiếng Nhật");
});
