import assert from "node:assert/strict";
import test from "node:test";
import { episodesOf, filmNameFrom } from "./episode-numbers.ts";

const check = (files: Record<string, string | null>) => assert.deepEqual(Object.fromEntries(Object.keys(files).map((name, i) => [name, episodesOf(Object.keys(files))[i]])), files);

test("a number that is marked as an episode is taken", () => {
  for (const [name, episode] of [
    ["Phim.S01E05.1080p.WEB-DL.x265.mkv", "5"],
    ["Phim - s1e5.mkv", "5"],
    ["Phim 1x05.mkv", "5"],
    ["DuongVe.E12.1080p.mp4", "12"],
    ["DuongVe_EP05_720p.mp4", "5"],
    ["Phim Ep 5.mp4", "5"],
    ["Phim Episode 105.mp4", "105"],
    ["Đường Về - Tập 5.mp4", "5"],
    ["duong ve tap 05 [Vietsub].mp4", "5"],
    ["Đường Về Phần 2 Tập 3.mp4", "3"],
    ["长安 第3集.mp4", "3"],
    ["长安第03话.mp4", "3"],
    ["长安 全40集 第3集.mp4", "3"],
    ["长安 40集全 第05集.mp4", "5"],
    ["Phim E05v2.mkv", "5"],
    ["Phim Tập 7.5.mp4", "7.5"],
    ["Phim.S01E01-E02.mkv", "1-2"],
    ["Phim.S01E01E02.mkv", "1-2"],
    ["Phim Tập 1-2.mp4", "1-2"],
    ["Phim.E05.DDP5.1.H.264.mkv", "5"],
    // With the accents typed apart, as macOS does.
    ["Phim Ta\u0323\u0302p 5.mp4", "5"],
    ["05.mp4", "5"],
  ])
    assert.deepEqual(episodesOf([name as string]), [episode], name as string);
});

test("without a sure number there is none", () => {
  for (const name of [
    "Phim.1080p.mp4",
    "Phim 2024.mp4",
    "Phim 1920x1080 60fps.mp4",
    "Phim 4K x264 10bit AAC2.0.mkv",
    "[Nhóm] Phim [A1B2C3D4].mkv",
    "长安 全40集.mp4",
    "Phim 2.mp4",
    "2012.mp4",
    "Step 5.mp4",
    // Which of the two?
    "Tập 3 và Tập 9.mp4",
    // The 5th of 40, or many in one?
    "Phim Tập 05-40.mp4",
    "20240105.mp4",
  ])
    assert.deepEqual(episodesOf([name]), [null], name);
});

test("numbers that only differ between the files are episodes", () => {
  check({ "01.mp4": "1", "02.mp4": "2", "10.mp4": "10" });
  check({ "Phim 2024 01.mp4": "1", "Phim 2024 02.mp4": "2" });
  check({ "[Nhóm] Phim - 05 [1080p][A1B2C3D4].mkv": "5", "[Nhóm] Phim - 06 [1080p][99B2C3D4].mkv": "6" });
  check({ "Phim_01.mp4": "1", "Phim 02.mp4": "2" });
  check({ "Phim (1).mp4": "1", "Phim (2).mp4": "2", "Phim.mp4": null });
  check({ "Phim 01-02.mp4": "1-2", "Phim 03-04.mp4": "3-4" });
  check({ "Phim 2 01.mp4": "1", "Phim 2 02.mp4": "2" });
  check({ "[SubsPlease] Frieren - 01 (1080p) [F02B9CEE].mkv": "1", "[SubsPlease] Frieren - 02 (1080p) [A1B2C3D4].mkv": "2" });
  check({ "Phim 7.mp4": "7", "Phim 7.5.mp4": "7.5", "Phim 8.mp4": "8" });
  // Each with a title of its own.
  check({ "01. Mở đầu.mp4": "1", "02. Gặp gỡ.mp4": "2", "03. Chia tay.mp4": "3" });
  // One odd name does not take the numbers of the others.
  check({ "Phim 01.mp4": "1", "Phim 02.mp4": "2", "Phim 03.mp4": "3", "Hậu trường.mp4": null });
});

test("numbers that mean something else are not guessed", () => {
  check({ "Tháng 5.mp4": null, "Mùa hè.mp4": null });
  check({ "Phim 2023.mp4": null, "Phim 2024.mp4": null });
  check({ "3 chàng ngốc.mp4": null, "5 anh em.mp4": null });
  // A season and an episode, not two episodes.
  check({ "Phim 1-02.mp4": null, "Phim 1-03.mp4": null });
  check({ "Phim 1 05.mp4": null, "Phim 2 05.mp4": null });
  check({ "Lesson 1.1.mp4": null, "Lesson 1.2.mp4": null, "Lesson 1.3.mp4": null });
  check({ "2024-01-05 họp.mp4": null, "2024-01-06 họp.mp4": null, "2024-01-07 họp.mp4": null });
  check({ "VID_20240101_101010.mp4": null, "VID_20240102_111111.mp4": null, "VID_20240103_121212.mp4": null });
  check({ "Phim.E01.mp4": "1", "Phim.E02.mp4": "2", "Phim.Final.1080p.mp4": null });
});

test("of two seasons only the larger one gets numbers", () => {
  check({ "Phim.S02E01.mp4": "1", "Phim.S02E02.mp4": "2", "Phim.S01E01.mp4": null });
});

test("a film is called like its folder", () => {
  const inside = (folder: string) => filmNameFrom([`${folder}\\Tập 1.mp4`, `${folder}\\Tập 2.mp4`]);
  assert.equal(inside("D:\\Phim\\Đường Về"), "Đường Về");
  assert.equal(inside("D:\\DuongVe.2024.1080p.WEB-DL"), "DuongVe");
  assert.equal(inside("D:\\[Nhóm] Mr_Robot [BD 1080p]"), "Mr Robot");
  assert.equal(inside("D:\\2012"), "");
  assert.equal(filmNameFrom(["/phim/Trường An/1.mp4"]), "Trường An");
});

test("without a telling folder the names of the files are used", () => {
  const inside = (...names: string[]) => filmNameFrom(names.map((name) => `D:\\Downloads\\${name}`));
  assert.equal(inside("DuongVe.E01.1080p.mp4", "DuongVe.E02.1080p.mp4"), "DuongVe");
  assert.equal(inside("Đường Về Tập 01.mp4", "Đường Về Tập 02.mp4"), "Đường Về");
  assert.equal(inside("Phim 2 01.mp4", "Phim 2 02.mp4"), "Phim 2");
  assert.equal(inside("Charade 1.mp4", "Charade 2.mp4"), "Charade");
  // Not cut within a word.
  assert.equal(inside("Đường Về.mp4", "Đường Vắng.mp4"), "Đường");
  assert.equal(inside("1.mp4", "2.mp4"), "");
  assert.equal(inside("Biển.mp4", "Núi.mp4"), "");
  assert.equal(filmNameFrom(["D:\\1.mp4", "D:\\2.mp4"]), "");
  assert.equal(filmNameFrom(["D:\\a\\Charade 1.mp4", "D:\\b\\Charade 2.mp4"]), "Charade");
  assert.equal(filmNameFrom([]), "");
});
