import assert from "node:assert/strict";
import { test } from "node:test";
import {
  areAllVideosMarked,
  autoFoundFor,
  batchSubtitlesSummary,
  effectiveSubtitleFile,
  fileAfterVideosChange,
  isAskedWords,
  joinFilmSelections,
  languageNoteFor,
  latestEpisodeWords,
  prefill,
  prefillProblemMessage,
  resolveSetupState,
  runDubStart,
  shouldLookupBeside,
  sourceFor,
  startBlockReason,
  subtitleSourceForStart,
  wordsNoteFor,
} from "./dub-start.ts";

test("sourceFor maps all four words sources to SubtitleSource", () => {
  assert.equal(sourceFor("listen", "D:\\a.srt"), null);
  assert.deepEqual(sourceFor("video", "D:\\a.srt"), { path: null, vietnamese: false, inVideo: true });
  assert.deepEqual(sourceFor("sourceFile", "D:\\a.srt"), { path: "D:\\a.srt", vietnamese: false });
  assert.deepEqual(sourceFor("sourceFile", null), { path: null, vietnamese: false });
  assert.deepEqual(sourceFor("vietnameseFile", "D:\\vi.vtt"), { path: "D:\\vi.vtt", vietnamese: true });
  assert.deepEqual(sourceFor("vietnameseFile", null), { path: null, vietnamese: true });
});

test("isAskedWords accepts only the four known values", () => {
  assert.equal(isAskedWords("listen"), true);
  assert.equal(isAskedWords("video"), true);
  assert.equal(isAskedWords("sourceFile"), true);
  assert.equal(isAskedWords("vietnameseFile"), true);
  assert.equal(isAskedWords("keep"), false);
  assert.equal(isAskedWords(null), false);
  assert.equal(isAskedWords(undefined), false);
  assert.equal(isAskedWords(123), false);
});

test("latestEpisodeWords picks the most recently created episode of the matching film", () => {
  const episodes = [
    { film: { id: "f1", name: "Phim A", episode: "01" }, created: 1000, askedWords: "listen" as const },
    { film: { id: "f2", name: "Phim B", episode: "01" }, created: 9000, askedWords: "vietnameseFile" as const },
    { film: { id: "f1", name: "Phim A", episode: "03" }, created: 3000, askedWords: "video" as const },
    { film: { id: "f1", name: "Phim A", episode: "02" }, created: 2000, askedWords: "sourceFile" as const },
  ];
  assert.equal(latestEpisodeWords(episodes, "f1"), "video");
  assert.equal(latestEpisodeWords(episodes, "f2"), "vietnameseFile");
  assert.equal(latestEpisodeWords(episodes, "missing"), null);
});

test("latestEpisodeWords returns null when the newest episode has unknown words", () => {
  const episodes = [
    { film: { id: "f1", name: "Phim A", episode: "01" }, created: 1000, askedWords: "video" as const },
    { film: { id: "f1", name: "Phim A", episode: "02" }, created: 2000, askedWords: null },
  ];
  assert.equal(latestEpisodeWords(episodes, "f1"), null);
  assert.equal(
    latestEpisodeWords([{ film: { id: "f1", name: "Phim A", episode: "01" }, created: 1000 }], "f1"),
    null,
  );
});

test("first run with no film and no last start leaves both empty", () => {
  assert.deepEqual(prefill({ film: null, last: null, labels: [["english"]] }), {
    language: null,
    languageFrom: null,
    words: null,
    wordsFrom: null,
    problem: null,
  });
});

test("mixed batch reports mixed even without last start", () => {
  assert.deepEqual(prefill({ film: null, last: null, labels: [["english"], ["japanese"]] }), {
    language: null,
    languageFrom: null,
    words: null,
    wordsFrom: null,
    problem: { kind: "mixed" },
  });
});

test("prefills language and words from last start when labels match", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "chinese", words: "video" },
      labels: [["chinese"]],
    }),
    {
      language: "chinese",
      languageFrom: "last",
      words: "video",
      wordsFrom: "last",
      problem: null,
    },
  );
});

test("while labels are still loading, language waits while words prefill from last start", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "english", words: "sourceFile" },
      labels: null,
    }),
    {
      language: null,
      languageFrom: null,
      words: "sourceFile",
      wordsFrom: "last",
      problem: null,
    },
  );
});

test("unmarked or unreadable videos still prefill from last start", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "english", words: "listen" },
      labels: [["unmarked"], [], null],
    }),
    {
      language: "english",
      languageFrom: "last",
      words: "listen",
      wordsFrom: "last",
      problem: null,
    },
  );
});

test("multi-track video matches when at least one track matches remembered language", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "japanese", words: "listen" },
      labels: [["english", "japanese"], ["unmarked"]],
    }),
    {
      language: "japanese",
      languageFrom: "last",
      words: "listen",
      wordsFrom: "last",
      problem: null,
    },
  );
});

test("different language clears only language and keeps words source", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "chinese", words: "vietnameseFile" },
      labels: [["japanese"]],
    }),
    {
      language: null,
      languageFrom: null,
      words: "vietnameseFile",
      wordsFrom: "last",
      problem: { kind: "otherLanguage", found: ["japanese"] },
    },
  );
});

test("single video with other language reports otherLanguage, not mixed", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "english", words: "listen" },
      labels: [["other"]],
    }),
    {
      language: null,
      languageFrom: null,
      words: "listen",
      wordsFrom: "last",
      problem: { kind: "otherLanguage", found: ["other"] },
    },
  );
});

test("single video with multiple non-matching tracks lists unique found languages", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "chinese", words: "listen" },
      labels: [["english", "japanese", "english", "unmarked"]],
    }),
    {
      language: null,
      languageFrom: null,
      words: "listen",
      wordsFrom: "last",
      problem: { kind: "otherLanguage", found: ["english", "japanese"] },
    },
  );
});

test("batch with conflicting languages reports mixed and keeps words source", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "english", words: "video" },
      labels: [["english"], ["japanese"]],
    }),
    {
      language: null,
      languageFrom: null,
      words: "video",
      wordsFrom: "last",
      problem: { kind: "mixed" },
    },
  );
});

test("batch where all marked videos share another language reports otherLanguage", () => {
  assert.deepEqual(
    prefill({
      film: null,
      last: { language: "english", words: "listen" },
      labels: [["english", "japanese"], ["japanese"], ["unmarked"]],
    }),
    {
      language: null,
      languageFrom: null,
      words: "listen",
      wordsFrom: "last",
      problem: { kind: "otherLanguage", found: ["japanese"] },
    },
  );
});

test("film language beats last start and ignores conflicting track labels", () => {
  assert.deepEqual(
    prefill({
      film: { language: "chinese", words: "video" },
      last: { language: "english", words: "listen" },
      labels: [["japanese"], ["english"]],
    }),
    {
      language: "chinese",
      languageFrom: "film",
      words: "video",
      wordsFrom: "episode",
      problem: null,
    },
  );
});

test("film with unknown episode words falls back to last start", () => {
  assert.deepEqual(
    prefill({
      film: { language: "japanese", words: null },
      last: { language: "english", words: "sourceFile" },
      labels: null,
    }),
    {
      language: "japanese",
      languageFrom: "film",
      words: "sourceFile",
      wordsFrom: "last",
      problem: null,
    },
  );
});

test("film with unknown episode words and no last start leaves words empty", () => {
  assert.deepEqual(
    prefill({
      film: { language: "english", words: null },
      last: null,
      labels: [["japanese"]],
    }),
    {
      language: "english",
      languageFrom: "film",
      words: null,
      wordsFrom: null,
      problem: null,
    },
  );
});

test("badge labels distinguish film, latest episode, and last start", () => {
  assert.equal(languageNoteFor("film"), "Theo phim");
  assert.equal(languageNoteFor("last"), "Như lần trước");
  assert.equal(languageNoteFor(null), undefined);
  assert.equal(wordsNoteFor("episode"), "Như tập gần nhất");
  assert.equal(wordsNoteFor("last"), "Như lần trước");
  assert.equal(wordsNoteFor(null), undefined);
});

test("prefillProblemMessage explains mixed batches and mismatched language tags", () => {
  assert.equal(prefillProblemMessage(null, "chinese", false), null);
  assert.equal(
    prefillProblemMessage({ kind: "mixed" }, "english", true),
    "Các video có nhãn ngôn ngữ khác nhau — cả lô dùng chung một tiếng gốc, hãy chọn.",
  );
  assert.equal(
    prefillProblemMessage({ kind: "otherLanguage", found: ["japanese"] }, "chinese", false),
    "Video có nhãn tiếng Nhật, khác tiếng Trung của lần trước. Hãy chọn lại tiếng gốc.",
  );
  assert.equal(
    prefillProblemMessage({ kind: "otherLanguage", found: ["other"] }, "english", false),
    "Video có nhãn ngôn ngữ khác tiếng Anh của lần trước. Hãy chọn lại tiếng gốc.",
  );
  assert.equal(
    prefillProblemMessage({ kind: "otherLanguage", found: ["japanese"] }, "chinese", true, false),
    "Có video mang nhãn tiếng Nhật, khác tiếng Trung của lần trước. Hãy chọn lại tiếng gốc.",
  );
});

test("batchSubtitlesSummary reports none, partial, and complete file matches", () => {
  assert.equal(
    batchSubtitlesSummary(0, 5, false),
    "Chưa có tệp tiếng gốc phù hợp cạnh video nào. Hãy chọn nguồn lấy lời khác.",
  );
  assert.equal(
    batchSubtitlesSummary(0, 5, true),
    "Chưa có tệp tiếng Việt phù hợp cạnh video nào. Hãy chọn nguồn lấy lời khác.",
  );
  assert.equal(batchSubtitlesSummary(3, 5, false), "3/5 video có tệp cùng tên, 2 video sẽ được nghe.");
  assert.equal(batchSubtitlesSummary(5, 5, true), "Cả 5 video đều có tệp phụ đề cùng tên.");
});

test("attaching to a film clears manual language while keeping chosen words and subtitle file", () => {
  const next = joinFilmSelections(
    { chosenLanguage: "english", chosenWords: "vietnameseFile", file: "D:\\sub\\x.vi.srt" },
    ["D:\\ep5.mkv"],
    ["D:\\ep5.mkv"],
  );
  assert.deepEqual(next, { chosenLanguage: null, chosenWords: "vietnameseFile", file: "D:\\sub\\x.vi.srt" });

  // When the attached video list changes (e.g. drops duplicates or becomes a batch), the single-video file is cleared.
  const multi = joinFilmSelections(
    { chosenLanguage: "english", chosenWords: "vietnameseFile", file: "D:\\sub\\x.vi.srt" },
    ["D:\\ep5.mkv"],
    ["D:\\ep5.mkv", "D:\\ep6.mkv"],
  );
  assert.deepEqual(multi, { chosenLanguage: null, chosenWords: "vietnameseFile", file: null });
});

test("changing the video list clears the previous single-video subtitle file", () => {
  assert.equal(fileAfterVideosChange(["D:\\ep5.mkv"], ["D:\\ep5.mkv"], "D:\\ep5.srt"), "D:\\ep5.srt");
  assert.equal(fileAfterVideosChange(["D:\\ep5.mkv"], ["D:\\ep5.mkv", "D:\\ep6.mkv"], "D:\\ep5.srt"), null);
  assert.equal(fileAfterVideosChange(["D:\\ep5.mkv", "D:\\ep6.mkv"], ["D:\\ep6.mkv"], "D:\\ep5.srt"), null);
  assert.equal(fileAfterVideosChange(["D:\\ep5.mkv"], ["D:\\ep6.mkv"], "D:\\ep5.srt"), null);
  assert.equal(fileAfterVideosChange(["D:\\ep5.mkv"], [], "D:\\ep5.srt"), null);
});

test("shouldLookupBeside triggers a new search whenever the selected subtitle path resets to null", () => {
  assert.equal(shouldLookupBeside(null), true);
  assert.equal(shouldLookupBeside("D:\\ep5.srt"), false);
});

test("subtitleSourceForStart omits any single-video file path when starting a batch", () => {
  assert.deepEqual(subtitleSourceForStart("sourceFile", "D:\\ep5.srt", false), { path: "D:\\ep5.srt", vietnamese: false });
  assert.deepEqual(subtitleSourceForStart("sourceFile", "D:\\ep5.srt", true), { path: null, vietnamese: false });
  assert.deepEqual(subtitleSourceForStart("vietnameseFile", "D:\\ep5.vi.srt", true), { path: null, vietnamese: true });
});

test("effectiveSubtitleFile discards auto-found files when words source or language changes and keeps user files", () => {
  const autoSource = { path: "D:\\PhimBo\\tap 5.srt", autoFor: autoFoundFor("sourceFile", "chinese") };
  assert.equal(effectiveSubtitleFile(autoSource, "sourceFile", "chinese"), "D:\\PhimBo\\tap 5.srt");
  // Switching to vietnameseFile (e.g. attaching to a film whose episode used Vietnamese subtitles) discards auto-found source file.
  assert.equal(effectiveSubtitleFile(autoSource, "vietnameseFile", "chinese"), null);
  // Switching source language (e.g. English prefill -> Chinese film) discards auto-found source file.
  assert.equal(effectiveSubtitleFile(autoSource, "sourceFile", "english"), null);

  const autoVi = { path: "D:\\PhimBo\\tap 5.vi.srt", autoFor: autoFoundFor("vietnameseFile", "chinese") };
  // Auto-found Vietnamese file stays valid when source language changes, but is discarded when words source changes.
  assert.equal(effectiveSubtitleFile(autoVi, "vietnameseFile", "english"), "D:\\PhimBo\\tap 5.vi.srt");
  assert.equal(effectiveSubtitleFile(autoVi, "sourceFile", "chinese"), null);

  // User-picked or dropped files (autoFor === null) are kept as-is.
  const manualOrDropped = { path: "D:\\sub\\tay.srt", autoFor: null };
  assert.equal(effectiveSubtitleFile(manualOrDropped, "sourceFile", "chinese"), "D:\\sub\\tay.srt");
  assert.equal(effectiveSubtitleFile(manualOrDropped, "vietnameseFile", "english"), "D:\\sub\\tay.srt");
  assert.equal(effectiveSubtitleFile(null, "sourceFile", "chinese"), null);
});

test("resolveSetupState keeps explicit user language when late track labels arrive matching or conflicting with last start", () => {
  const whileLoading = resolveSetupState({
    chosenLanguage: "chinese",
    chosenWords: null,
    film: null,
    last: { language: "english", words: "listen" },
    labels: null,
    many: false,
  });
  assert.equal(whileLoading.language, "chinese");
  assert.equal(whileLoading.waitingForLabels, false);
  assert.equal(whileLoading.languageNote, undefined);

  // Late labels match `last.language` so prefill produces "english", yet explicit "chinese" must still win.
  const afterMatchingLateLabels = resolveSetupState({
    chosenLanguage: "chinese",
    chosenWords: null,
    film: null,
    last: { language: "english", words: "listen" },
    labels: [["english"]],
    many: false,
  });
  assert.equal(afterMatchingLateLabels.filled.language, "english");
  assert.equal(afterMatchingLateLabels.language, "chinese");
  assert.equal(afterMatchingLateLabels.languageNote, undefined);
  assert.equal(afterMatchingLateLabels.languageWarning, null);

  const afterLateLabels = resolveSetupState({
    chosenLanguage: "chinese",
    chosenWords: null,
    film: null,
    last: { language: "english", words: "listen" },
    labels: [["japanese"]],
    many: false,
  });
  assert.equal(afterLateLabels.language, "chinese");
  assert.equal(afterLateLabels.languageWarning, null);
  assert.equal(afterLateLabels.words, "listen");

  // Partial batch labels use accurate singular-tolerant wording.
  assert.equal(areAllVideosMarked([["unmarked"], ["japanese"], ["unmarked"]]), false);
  assert.equal(areAllVideosMarked([["japanese"], ["japanese"]]), true);
  const partialBatch = resolveSetupState({
    chosenLanguage: null,
    chosenWords: null,
    film: null,
    last: { language: "chinese", words: "listen" },
    labels: [["unmarked"], ["japanese"], ["unmarked"]],
    many: true,
  });
  assert.equal(
    partialBatch.languageWarning,
    "Có video mang nhãn tiếng Nhật, khác tiếng Trung của lần trước. Hãy chọn lại tiếng gốc.",
  );
});

test("startBlockReason locks start while waiting for labels or missing single/batch subtitle files", () => {
  const base = {
    ready: true,
    waitingForLabels: false,
    language: "chinese" as const,
    words: "listen" as const,
    blocked: null,
    lacksModels: false,
    lacksReader: false,
    many: false,
    file: null as string | null,
    batchFoundCount: null as number | null,
    readAloud: true,
    voice: "mai_anh",
    creating: false,
  };
  assert.equal(startBlockReason(base), null);
  assert.equal(startBlockReason({ ...base, waitingForLabels: true, language: null }), "waitingForLabels");
  assert.equal(startBlockReason({ ...base, words: "sourceFile", file: null }), "lacksFile");
  assert.equal(startBlockReason({ ...base, words: "sourceFile", file: "D:\\a.srt" }), null);
  assert.equal(startBlockReason({ ...base, many: true, words: "vietnameseFile", batchFoundCount: null }), "lacksBatchFiles");
  assert.equal(startBlockReason({ ...base, many: true, words: "vietnameseFile", batchFoundCount: 0 }), "lacksBatchFiles");
  assert.equal(startBlockReason({ ...base, many: true, words: "vietnameseFile", batchFoundCount: 2 }), null);
});

test("runDubStart remembers choices only after creation or queue addition actually succeeds", async () => {
  let remembered = 0;
  let singleDone = 0;

  // Single creation fails before invoking onCreated -> must not remember.
  const singleFailed = await runDubStart({
    lineUp: false,
    queueAdd: async () => [],
    createSingle: async () => {},
    onRemember: () => {
      remembered += 1;
    },
    onQueueDone: () => {},
    onSingleDone: () => {
      singleDone += 1;
    },
  });
  assert.equal(singleFailed, false);
  assert.equal(remembered, 0);
  assert.equal(singleDone, 0);

  // Single creation invokes onCreated -> remembers once.
  const events: string[] = [];
  const singleOk = await runDubStart({
    lineUp: false,
    queueAdd: async () => [],
    createSingle: async (onCreated) => {
      events.push("creating");
      onCreated();
    },
    onRemember: () => {
      events.push("remember");
      remembered += 1;
    },
    onQueueDone: () => {},
    onSingleDone: () => {
      events.push("done");
      singleDone += 1;
    },
  });
  assert.equal(singleOk, true);
  assert.deepEqual(events, ["creating", "remember", "done"]);
  assert.equal(remembered, 1);

  // Queue adds 0 videos -> must not remember.
  let queueDone = 0;
  const queueEmpty = await runDubStart({
    lineUp: true,
    queueAdd: async () => [],
    createSingle: async () => {},
    onRemember: () => {
      remembered += 1;
    },
    onQueueDone: () => {
      queueDone += 1;
    },
    onSingleDone: () => {},
  });
  assert.equal(queueEmpty, false);
  assert.equal(remembered, 1);
  assert.equal(queueDone, 0);

  // Queue adds at least one video -> remembers and runs onQueueDone.
  const queueOk = await runDubStart({
    lineUp: true,
    queueAdd: async () => ["id1"],
    createSingle: async () => {},
    onRemember: () => {
      remembered += 1;
    },
    onQueueDone: () => {
      queueDone += 1;
    },
    onSingleDone: () => {},
  });
  assert.equal(queueOk, true);
  assert.equal(remembered, 2);
  assert.equal(queueDone, 1);
});
