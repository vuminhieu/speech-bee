import assert from "node:assert/strict";
import { test } from "node:test";
import {
  applySubmitVerification,
  buildExportChoice,
  canSubmitExport,
  exportStopNotice,
  exportWorkNotice,
  folderOf,
  missingVoiceForExport,
  nameTakenNotice,
  optionsFooterState,
  outdatedWordsNotice,
  splitFilePath,
  stoppedAfterSaveNotice,
  stoppedBeforeSaveNotice,
} from "./dub-export.ts";
import type { ExportChoice, ExportPlan } from "./dubbing-api.ts";

const mark = { bytes: 1234, modified: { secs_since_epoch: 1000, nanos_since_epoch: 0 } };

function samplePlan(more: Partial<ExportPlan> = {}): ExportPlan {
  return {
    newPlace: "D:\\Videos\\PhimA\\tap-01 (tiếng Việt 2).mp4",
    nameTaken: false,
    replace: {
      path: "D:\\Videos\\PhimA\\tap-01 (tiếng Việt).mp4",
      seen: mark,
      refusal: null,
    },
    refusal: null,
    linesToRead: 0,
    linesReadAloud: 10,
    outdatedWords: false,
    neededBytes: 1_000_000,
    freeBytes: 10_000_000,
    ...more,
  };
}

test("splitFilePath and folderOf separate Windows folders, drive roots, stems, and extensions", () => {
  assert.deepEqual(splitFilePath("D:\\Videos\\PhimA\\tap-01.mp4"), {
    folder: "D:\\Videos\\PhimA",
    stem: "tap-01",
    extension: ".mp4",
  });
  assert.deepEqual(splitFilePath("D:\\tap-01.mkv"), {
    folder: "D:\\",
    stem: "tap-01",
    extension: ".mkv",
  });
  assert.deepEqual(splitFilePath("/tmp/movie.v2.mp4"), {
    folder: "/tmp",
    stem: "movie.v2",
    extension: ".mp4",
  });
  assert.equal(folderOf("D:\\Videos\\PhimA\\tap-01.mp4"), "D:\\Videos\\PhimA\\");
  assert.equal(folderOf("D:\\tap-01.mkv"), "D:\\");
  assert.equal(folderOf("tap-01.mp4"), "");
});

test("outdatedWordsNotice points above the video in editor, adds Xem và sửa lời from done screen, and hides otherwise", () => {
  const base = {
    adds: "both" as const,
    waitsForReview: false,
    trimmed: false,
    nextStep: null,
    sound: { path: "dubbed.wav", version: 1 },
    outdatedWords: true,
  };
  const editorText = outdatedWordsNotice(base, "both", false);
  assert.ok(editorText !== null && editorText.includes("phía trên video") && !editorText.includes("dưới video") && !editorText.includes("Xem và sửa lời"));

  const doneText = outdatedWordsNotice(base, "both", true);
  assert.ok(doneText !== null && doneText.includes("Xem và sửa lời") && doneText.includes("phía trên video"));

  // Hidden when pronunciation did not change, or when exporting subtitles-only, or when waiting for review.
  assert.equal(outdatedWordsNotice({ ...base, outdatedWords: false }, "both", false), null);
  assert.equal(outdatedWordsNotice(base, "subtitles", false), null);
  assert.equal(outdatedWordsNotice({ ...base, waitsForReview: true }, "both", false), null);
  // Project originally subtitles-only has no "Đọc lại câu bị đổi" button above the video, so notice stays hidden.
  assert.equal(outdatedWordsNotice({ ...base, adds: "subtitles" }, "both", false), null);
});

test("canSubmitExport blocks on missing plan, planError, refusals, each replace guard independently, or missing voices", () => {
  const ready = samplePlan();
  assert.equal(canSubmitExport({ plan: ready, planError: null, mode: "new", loading: false, submitting: false, missingVoice: null }), true);
  assert.equal(canSubmitExport({ plan: ready, planError: null, mode: "replace", loading: false, submitting: false, missingVoice: null }), true);

  // Blocked while loading, submitting, missing voice, or when the latest plan refresh failed.
  assert.equal(canSubmitExport({ plan: ready, mode: "new", loading: true, submitting: false, missingVoice: null }), false);
  assert.equal(canSubmitExport({ plan: ready, mode: "new", loading: false, submitting: true, missingVoice: null }), false);
  assert.equal(canSubmitExport({ plan: ready, mode: "new", loading: false, submitting: false, missingVoice: "missing" }), false);
  assert.equal(canSubmitExport({ plan: ready, planError: "Lỗi đọc thư mục", mode: "new", loading: false, submitting: false, missingVoice: null }), false);

  // Blocked when replace is unavailable (no previous export).
  const noReplace = samplePlan({ replace: null });
  assert.equal(canSubmitExport({ plan: noReplace, mode: "replace", loading: false, submitting: false, missingVoice: null }), false);
  assert.equal(canSubmitExport({ plan: noReplace, mode: "new", loading: false, submitting: false, missingVoice: null }), true);

  // Blocked when replace has seen === null alone (even if refusal === null).
  const missingSeenOnly = samplePlan({
    replace: { path: "D:\\a.mp4", seen: null, refusal: null },
  });
  assert.equal(canSubmitExport({ plan: missingSeenOnly, mode: "replace", loading: false, submitting: false, missingVoice: null }), false);
  assert.equal(canSubmitExport({ plan: missingSeenOnly, mode: "new", loading: false, submitting: false, missingVoice: null }), true);

  // Blocked when replace has refusal !== null alone (even if seen !== null).
  const refusalOnly = samplePlan({
    replace: { path: "D:\\a.mp4", seen: mark, refusal: { code: "otherKind", message: "Khác kiểu" } },
  });
  assert.equal(canSubmitExport({ plan: refusalOnly, mode: "replace", loading: false, submitting: false, missingVoice: null }), false);
  assert.equal(canSubmitExport({ plan: refusalOnly, mode: "new", loading: false, submitting: false, missingVoice: null }), true);

  // Blocked when destination itself has a refusal (badName, folderGone, noSpace).
  const badName = samplePlan({ refusal: { code: "badName", message: "Tên không hợp lệ" } });
  assert.equal(canSubmitExport({ plan: badName, mode: "new", loading: false, submitting: false, missingVoice: null }), false);
});

test("applySubmitVerification keeps export button usable after transient submit-time refusals", () => {
  const replaceChoice: ExportChoice = {
    adds: "both",
    burnSubtitles: false,
    place: { kind: "replace", path: "D:\\Videos\\PhimA\\tap-01 (tiếng Việt).mp4", seen: mark },
  };
  const newChoice: ExportChoice = {
    adds: "both",
    burnSubtitles: false,
    place: { kind: "new", at: { folder: "D:\\Videos\\PhimA", stem: "tap-01" } },
  };

  // File in use at submit time: clears plan.refusal so user can retry replace OR switch to new file.
  const inUseVerified = samplePlan({
    refusal: { code: "inUse", message: "Tệp cũ đang mở ở chương trình khác." },
  });
  const inUseOutcome = applySubmitVerification(inUseVerified, replaceChoice);
  assert.equal(inUseOutcome.proceed, false);
  assert.equal(inUseOutcome.plan.refusal, null);
  assert.equal(inUseOutcome.nextMode, "replace");
  assert.equal(inUseOutcome.submitRefusal, "Tệp cũ đang mở ở chương trình khác.");
  assert.equal(canSubmitExport({ plan: inUseOutcome.plan, mode: "replace", loading: false, submitting: false, missingVoice: null }), true);
  assert.equal(canSubmitExport({ plan: inUseOutcome.plan, mode: "new", loading: false, submitting: false, missingVoice: null }), true);

  // Low disk space at submit time: also surfaces in submitRefusal without permanently locking the button.
  const noSpaceOutcome = applySubmitVerification(
    samplePlan({ refusal: { code: "noSpace", message: "Ổ đĩa không đủ dung lượng trống." } }),
    newChoice,
  );
  assert.equal(noSpaceOutcome.proceed, false);
  assert.equal(noSpaceOutcome.plan.refusal, null);
  assert.equal(noSpaceOutcome.submitRefusal, "Ổ đĩa không đủ dung lượng trống.");
  assert.equal(canSubmitExport({ plan: noSpaceOutcome.plan, mode: "new", loading: false, submitting: false, missingVoice: null }), true);

  // Field refusals (badName, folderGone) remain in plan.refusal so inline field validation highlights them.
  const badNameOutcome = applySubmitVerification(
    samplePlan({ refusal: { code: "badName", message: "Tên không hợp lệ" } }),
    newChoice,
  );
  assert.equal(badNameOutcome.proceed, false);
  assert.equal(badNameOutcome.plan.refusal?.code, "badName");
  assert.equal(badNameOutcome.submitRefusal, null);

  const folderGoneOutcome = applySubmitVerification(
    samplePlan({ refusal: { code: "folderGone", message: "Thư mục không còn tồn tại" } }),
    newChoice,
  );
  assert.equal(folderGoneOutcome.proceed, false);
  assert.equal(folderGoneOutcome.plan.refusal?.code, "folderGone");
  assert.equal(folderGoneOutcome.submitRefusal, null);

  // Refusal alongside a newly locked replace falls back from "replace" to "new".
  const refusalAndLockedReplace = applySubmitVerification(
    samplePlan({
      refusal: { code: "noSpace", message: "Hết dung lượng" },
      replace: { path: "D:\\Videos\\PhimA\\tap-01 (tiếng Việt).mp4", seen: null, refusal: { code: "gone", message: "Đã mất" } },
    }),
    replaceChoice,
  );
  assert.equal(refusalAndLockedReplace.proceed, false);
  assert.equal(refusalAndLockedReplace.nextMode, "new");
  assert.equal(refusalAndLockedReplace.plan.refusal, null);
  assert.equal(refusalAndLockedReplace.submitRefusal, "Hết dung lượng");

  // Replace becomes unavailable for each individual guard independently (replace=null, seen=null only, refusal!=null only).
  const replaceNullOutcome = applySubmitVerification(samplePlan({ replace: null }), replaceChoice);
  assert.equal(replaceNullOutcome.proceed, false);
  assert.equal(replaceNullOutcome.nextMode, "new");
  assert.ok(replaceNullOutcome.submitRefusal !== null);

  const replaceMissingSeenOnly = applySubmitVerification(
    samplePlan({ replace: { path: "D:\\Videos\\PhimA\\tap-01 (tiếng Việt).mp4", seen: null, refusal: null } }),
    replaceChoice,
  );
  assert.equal(replaceMissingSeenOnly.proceed, false);
  assert.equal(replaceMissingSeenOnly.nextMode, "new");
  assert.ok(replaceMissingSeenOnly.submitRefusal !== null);

  const replaceRefusalOnly = applySubmitVerification(
    samplePlan({
      replace: { path: "D:\\Videos\\PhimA\\tap-01 (tiếng Việt).mp4", seen: mark, refusal: { code: "changedOutside", message: "Tệp đã bị sửa." } },
    }),
    replaceChoice,
  );
  assert.equal(replaceRefusalOnly.proceed, false);
  assert.equal(replaceRefusalOnly.nextMode, "new");
  assert.equal(replaceRefusalOnly.submitRefusal, "Tệp đã bị sửa.");

  // Clean verification proceeds immediately.
  const okOutcome = applySubmitVerification(samplePlan(), replaceChoice);
  assert.equal(okOutcome.proceed, true);
  assert.equal(okOutcome.submitRefusal, null);
});

test("missingVoiceForExport checks both project voice and per-line voices only when reading is needed", () => {
  const project = { voice: "v1", lines: [{ voice: null, skip: false }, { voice: "v2", skip: false }, { voice: "gone", skip: true }] };
  const voices = [{ id: "v1" }, { id: "v2" }];
  assert.equal(missingVoiceForExport(project, "both", { linesToRead: 2 }, voices), null);
  assert.ok(missingVoiceForExport(project, "both", { linesToRead: 2 }, [{ id: "v1" }]) !== null);
  assert.ok(missingVoiceForExport(project, "both", { linesToRead: 2 }, [{ id: "v2" }]) !== null);
  // Not blocked when 0 lines need reading or when exporting Vietsub.
  assert.equal(missingVoiceForExport(project, "both", { linesToRead: 0 }, []), null);
  assert.equal(missingVoiceForExport(project, "subtitles", { linesToRead: 2 }, []), null);
});

test("buildExportChoice validates every replace precondition and notices format durations accurately", () => {
  const plan = samplePlan();
  assert.deepEqual(
    buildExportChoice({ adds: "both", burnSubtitles: true, mode: "new", editingPlace: false, folder: "", stem: "", plan }),
    { adds: "both", burnSubtitles: true, place: { kind: "new", at: null } },
  );
  assert.deepEqual(
    buildExportChoice({ adds: "subtitles", burnSubtitles: false, mode: "new", editingPlace: true, folder: "D:\\Out", stem: "custom", plan }),
    { adds: "subtitles", burnSubtitles: false, place: { kind: "new", at: { folder: "D:\\Out", stem: "custom" } } },
  );
  assert.deepEqual(
    buildExportChoice({ adds: "both", burnSubtitles: false, mode: "replace", editingPlace: false, folder: "", stem: "", plan }),
    { adds: "both", burnSubtitles: false, place: { kind: "replace", path: plan.replace!.path, seen: mark } },
  );

  // Replace mode returns null for each individual missing guard.
  assert.equal(buildExportChoice({ adds: "both", burnSubtitles: false, mode: "replace", editingPlace: false, folder: "", stem: "", plan: null }), null);
  assert.equal(buildExportChoice({ adds: "both", burnSubtitles: false, mode: "replace", editingPlace: false, folder: "", stem: "", plan: samplePlan({ replace: null }) }), null);
  assert.equal(
    buildExportChoice({
      adds: "both",
      burnSubtitles: false,
      mode: "replace",
      editingPlace: false,
      folder: "",
      stem: "",
      plan: samplePlan({ replace: { path: "D:\\a.mp4", seen: null, refusal: null } }),
    }),
    null,
  );
  assert.equal(
    buildExportChoice({
      adds: "both",
      burnSubtitles: false,
      mode: "replace",
      editingPlace: false,
      folder: "",
      stem: "",
      plan: samplePlan({ replace: { path: "D:\\a.mp4", seen: mark, refusal: { code: "readOnly", message: "Chỉ đọc" } } }),
    }),
    null,
  );

  const partial = exportWorkNotice({ linesToRead: 3, linesReadAloud: 10 }, "both", false, 600);
  const full = exportWorkNotice({ linesToRead: 10, linesReadAloud: 10 }, "both", false, 600);
  assert.match(partial, /3 câu đã sửa \(mất .+?\)/);
  assert.match(full, /đọc mọi câu \(mất .+?\)/);
  assert.notEqual(partial.match(/mất (.+?)\)/)?.[1], full.match(/mất (.+?)\)/)?.[1]);
  assert.match(exportWorkNotice({ linesToRead: 0, linesReadAloud: 0 }, "subtitles", true, 100), /nén lại/);
  assert.match(exportWorkNotice({ linesToRead: 0, linesReadAloud: 10 }, "both", false, 100), /đều đã có giọng/);
  assert.match(nameTakenNotice("D:\\Out\\tap-01 2.mp4"), /tap-01 2\.mp4/);

  assert.equal(stoppedBeforeSaveNotice(true), "Đã dừng. Bản cũ vẫn còn nguyên.");
  assert.equal(stoppedBeforeSaveNotice(false), "Đã dừng.");
  assert.equal(stoppedAfterSaveNotice({ replaced: false, afterStop: false }), null);
  assert.match(stoppedAfterSaveNotice({ replaced: false, afterStop: true }) ?? "", /đã được lưu trước khi kịp dừng/);
  assert.match(stoppedAfterSaveNotice({ replaced: true, afterStop: true }) ?? "", /đã thay bản cũ/);
});

test("optionsFooterState removes overwrite choice and covers all redo, review, and save combinations", () => {
  // Unchanged and up to date: only "Đóng".
  assert.deepEqual(
    optionsFooterState({ changed: false, onlySaves: false, redoFrom: "video", stops: false, hadVideo: true, upToDate: true }),
    { secondaryLabel: "Đóng", primaryLabel: null, primarySavesOnly: false, outputNote: null },
  );
  // Save only while waiting for review (changed + hadVideo shows "Sau khi duyệt, ...").
  assert.deepEqual(
    optionsFooterState({ changed: true, onlySaves: true, redoFrom: "video", stops: false, hadVideo: true, upToDate: false }),
    {
      secondaryLabel: null,
      primaryLabel: "Lưu tùy chọn",
      primarySavesOnly: true,
      outputNote: "Tùy chọn sẽ được lưu. Sau khi duyệt, bấm “Xuất video” để xuất bản mới hoặc ghi đè.",
    },
  );
  // Save only when unchanged or without previous video has no outputNote.
  assert.equal(
    optionsFooterState({ changed: false, onlySaves: true, redoFrom: "video", stops: false, hadVideo: true, upToDate: false }).outputNote,
    null,
  );
  assert.equal(
    optionsFooterState({ changed: true, onlySaves: true, redoFrom: "video", stops: false, hadVideo: false, upToDate: false }).outputNote,
    null,
  );
  // Re-extract words and stop for review: primary is "Lấy lời để duyệt", secondary depends on changed.
  assert.deepEqual(
    optionsFooterState({ changed: false, onlySaves: false, redoFrom: "words", stops: true, hadVideo: true, upToDate: false }),
    {
      secondaryLabel: "Đóng",
      primaryLabel: "Lấy lời để duyệt",
      primarySavesOnly: false,
      outputNote: "Dịch lại sẽ ra tệp mới sau khi duyệt; bản video cũ được giữ nguyên.",
    },
  );
  assert.equal(
    optionsFooterState({ changed: true, onlySaves: false, redoFrom: "words", stops: true, hadVideo: false, upToDate: false }).secondaryLabel,
    "Chỉ lưu",
  );
  assert.equal(
    optionsFooterState({ changed: true, onlySaves: false, redoFrom: "words", stops: true, hadVideo: false, upToDate: false }).outputNote,
    null,
  );
  // Re-translate and stop for review.
  const reviewTranslate = optionsFooterState({ changed: true, onlySaves: false, redoFrom: "translation", stops: true, hadVideo: true, upToDate: false });
  assert.equal(reviewTranslate.secondaryLabel, "Chỉ lưu");
  assert.equal(reviewTranslate.primaryLabel, "Dịch lại để duyệt");
  assert.equal(reviewTranslate.primarySavesOnly, false);
  assert.match(reviewTranslate.outputNote ?? "", /tệp mới/);
  // Re-translate straight through: always new file, never overwrites.
  const straightTranslate = optionsFooterState({ changed: true, onlySaves: false, redoFrom: "translation", stops: false, hadVideo: true, upToDate: false });
  assert.equal(straightTranslate.secondaryLabel, "Chỉ lưu");
  assert.equal(straightTranslate.primaryLabel, "Dịch lại và tạo tệp mới");
  assert.match(straightTranslate.outputNote ?? "", /không ghi đè bản cũ/);
  // Re-extract words straight through.
  const straightWords = optionsFooterState({ changed: false, onlySaves: false, redoFrom: "words", stops: false, hadVideo: true, upToDate: false });
  assert.equal(straightWords.secondaryLabel, "Đóng");
  assert.equal(straightWords.primaryLabel, "Lấy lời và tạo tệp mới");
  // Settings change with existing export: creates a new file, directs overwrite to "Xuất video".
  const newCopy = optionsFooterState({ changed: true, onlySaves: false, redoFrom: "video", stops: false, hadVideo: true, upToDate: false });
  assert.equal(newCopy.secondaryLabel, "Chỉ lưu");
  assert.equal(newCopy.primaryLabel, "Tạo tệp mới");
  assert.match(newCopy.outputNote ?? "", /Xuất video/);
  // First video ever.
  const firstVideo = optionsFooterState({ changed: true, onlySaves: false, redoFrom: "video", stops: false, hadVideo: false, upToDate: false });
  assert.equal(firstVideo.secondaryLabel, "Chỉ lưu");
  assert.equal(firstVideo.primaryLabel, "Tạo video");
  assert.equal(firstVideo.outputNote, null);
});

test("exportStopNotice reports intact old video, lost or unsure old video, and post-save stops accurately", () => {
  // 1) Stopped before placement with verified intact old video.
  assert.deepEqual(
    exportStopNotice({ stopped: true, oldIntact: true, replaced: false, afterStop: false }),
    { message: "Đã dừng. Bản cũ vẫn còn nguyên.", stoppedBeforeSave: true },
  );

  // 2) Stopped before placement when old video is missing, modified, or unverified.
  assert.deepEqual(
    exportStopNotice({ stopped: true, oldIntact: false, replaced: false, afterStop: false }),
    { message: "Đã dừng.", stoppedBeforeSave: true },
  );
  assert.deepEqual(
    exportStopNotice({ stopped: true, oldIntact: undefined, replaced: false, afterStop: false }),
    { message: "Đã dừng.", stoppedBeforeSave: true },
  );

  // 3) Stopped after the new video was already saved on disk (both overwrite and new-copy paths).
  assert.deepEqual(
    exportStopNotice({ stopped: false, oldIntact: false, replaced: true, afterStop: true }),
    { message: "Video mới đã được lưu trước khi kịp dừng và đã thay bản cũ.", stoppedBeforeSave: false },
  );
  assert.deepEqual(
    exportStopNotice({ stopped: false, oldIntact: false, replaced: false, afterStop: true }),
    { message: "Video mới đã được lưu trước khi kịp dừng.", stoppedBeforeSave: false },
  );

  // Completed without stopping produces no stop notice.
  assert.equal(exportStopNotice({ stopped: false, oldIntact: false, replaced: true, afterStop: false }), null);
  assert.equal(exportStopNotice({ replaced: false, afterStop: false }), null);
});
