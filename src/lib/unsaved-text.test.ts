import assert from "node:assert/strict";
import { test } from "node:test";
import {
  acknowledgeSaveFailure,
  confirmBeforeUpdate,
  describeCloseFailure,
  FailedChangeTracker,
  finalizeSaveAll,
  hasPendingTyped,
  hasTypedText,
  keysForLineChanges,
  keysForTextSwaps,
  nextEditOrder,
  notifyFieldDiscarded,
  notifyFieldSaved,
  onBeforeClose,
  onFieldDiscarded,
  prepareFieldSave,
  reconcileSavedText,
  registeredTypedFields,
  registeredTypedLines,
  registerTyped,
  registerUpdateGuard,
  SAVE_TIMEOUT_MS,
  type SaveResult,
  saveBeforeClose,
  saveBeforeCloseWithTimeout,
  saveTyped,
  saveTypedInOrder,
} from "./unsaved-text.ts";

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

test("saveTyped succeeds when nothing is registered and does not cache a stale empty run", async () => {
  assert.equal(SAVE_TIMEOUT_MS, 5000);
  assert.equal(hasTypedText(), false);
  const emptyRun = saveTyped();
  let saved = false;
  const off = registerTyped({
    line: 6,
    save: async () => {
      saved = true;
      return true;
    },
  });
  try {
    const nextRun = saveTyped();
    assert.notEqual(nextRun, emptyRun);
    assert.deepEqual(await emptyRun, { ok: true });
    assert.deepEqual(await nextRun, { ok: true });
    assert.equal(saved, true);
  } finally {
    off();
  }
});

test("saveTyped saves every registered field, ignores non-positive line numbers, and skips unregistered ones", async () => {
  const saved: number[] = [];
  const off1 = registerTyped({
    line: 4,
    save: async () => {
      saved.push(4);
      return true;
    },
  });
  const off2 = registerTyped({
    line: 9,
    save: async () => {
      saved.push(9);
      return true;
    },
  });
  const off3 = registerTyped({
    line: 12,
    save: async () => {
      saved.push(12);
      return true;
    },
  });
  const offBad = registerTyped({
    line: 0,
    save: async () => true,
  });

  try {
    assert.equal(hasTypedText(), true);
    assert.deepEqual(registeredTypedLines(), [4, 9, 12]);
    // Simulate Esc cancelling edits on line 9 before closing.
    off2();
    const result = await saveTyped();
    assert.deepEqual(result, { ok: true });
    assert.deepEqual(saved, [4, 12]);
  } finally {
    off1();
    off2();
    off3();
    offBad();
  }
  assert.equal(hasTypedText(), false);
});

test("saveTyped attempts all fields, reports sorted deduplicated failed lines with canRetry, and allows retry", async () => {
  let attempt = 0;
  const called: number[] = [];

  const off14 = registerTyped({
    line: 14,
    save: async () => {
      called.push(14);
      attempt++;
      return attempt >= 2;
    },
  });
  const off3 = registerTyped({
    line: 3,
    save: async () => {
      called.push(3);
      return true;
    },
  });
  const off14Dup = registerTyped({
    line: 14,
    save: async () => {
      called.push(14);
      return attempt >= 2;
    },
  });
  const off2 = registerTyped({
    line: 2,
    save: async () => {
      called.push(2);
      if (attempt < 2) throw new Error("Ổ đĩa đầy");
      return true;
    },
  });

  try {
    const first = await saveTyped();
    assert.deepEqual(first, { ok: false, lines: [2, 14], message: "Ổ đĩa đầy", canRetry: true });
    assert.deepEqual(called, [14, 3, 14, 2]);
    off3();

    const retry = await saveTyped();
    assert.deepEqual(retry, { ok: true });
  } finally {
    off14();
    off3();
    off14Dup();
    off2();
  }
});

test("concurrent saveTyped returns the in-flight result instead of fake success", async () => {
  const gate = deferred<boolean>();
  let calls = 0;
  const off = registerTyped({
    line: 7,
    save: () => {
      calls++;
      return gate.promise;
    },
  });

  try {
    const p1 = saveTyped();
    const p2 = saveTyped();
    assert.equal(p1, p2);
    assert.equal(calls, 1);

    gate.resolve(false);
    const [r1, r2] = await Promise.all([p1, p2]);
    assert.deepEqual(r1, { ok: false, lines: [7], message: null, canRetry: true });
    assert.deepEqual(r2, { ok: false, lines: [7], message: null, canRetry: true });
  } finally {
    off();
  }
});

test("saveTyped skips an entry unregistered while an earlier entry is saving", async () => {
  const gate = deferred<boolean>();
  let secondCalled = false;
  let off2 = () => {};

  const off1 = registerTyped({
    line: 1,
    save: () => gate.promise,
  });
  off2 = registerTyped({
    line: 2,
    save: async () => {
      secondCalled = true;
      return true;
    },
  });

  try {
    const pending = saveTyped();
    off2();
    gate.resolve(true);
    assert.deepEqual(await pending, { ok: true });
    assert.equal(secondCalled, false);
  } finally {
    off1();
    off2();
  }
});

test("saveBeforeClose uses registered onBeforeClose savers and shares in-flight runs", async () => {
  const gate = deferred<SaveResult>();
  let calls = 0;
  const off = onBeforeClose(() => {
    calls++;
    return gate.promise;
  });

  try {
    const p1 = saveBeforeClose();
    const p2 = saveBeforeClose();
    assert.equal(p1, p2);
    assert.equal(calls, 1);

    gate.resolve({ ok: false, lines: [14, 5, 14], message: "Không ghi được tệp", canRetry: true });
    const [r1, r2] = await Promise.all([p1, p2]);
    assert.deepEqual(r1, {
      ok: false,
      lines: [5, 14],
      message: "Không ghi được tệp",
      canRetry: true,
      priorFailureKind: undefined,
    });
    assert.deepEqual(r2, r1);
  } finally {
    off();
  }
});

test("saveBeforeClose skips a saver unregistered while an earlier saver is running", async () => {
  const gate = deferred<SaveResult>();
  let secondCalled = false;
  let off2 = () => {};

  const off1 = onBeforeClose(() => gate.promise);
  off2 = onBeforeClose(async () => {
    secondCalled = true;
    return { ok: true };
  });

  try {
    const pending = saveBeforeClose();
    off2();
    gate.resolve({ ok: true });
    assert.deepEqual(await pending, { ok: true });
    assert.equal(secondCalled, false);
  } finally {
    off1();
    off2();
  }
});

test("saveBeforeClose falls back to saveTyped when no onBeforeClose saver is registered", async () => {
  const off = registerTyped({
    line: 8,
    save: async () => false,
  });
  try {
    assert.deepEqual(await saveBeforeClose(), { ok: false, lines: [8], message: null, canRetry: true });
  } finally {
    off();
  }
});

test("saveBeforeClose merges multiple savers and catches thrown errors", async () => {
  const off1 = onBeforeClose(async () => ({ ok: false, lines: [10], message: null, canRetry: true }));
  const off2 = onBeforeClose(async () => {
    throw new Error("Mất quyền ghi");
  });
  const off3 = onBeforeClose(async () => ({ ok: false, lines: [3], message: "Lỗi sau", canRetry: false, priorFailureKind: "other" }));

  try {
    assert.deepEqual(await saveBeforeClose(), {
      ok: false,
      lines: [3, 10],
      message: "Mất quyền ghi",
      canRetry: true,
      priorFailureKind: "other",
    });
  } finally {
    off1();
    off2();
    off3();
  }
});

test("FailedChangeTracker clears only the key that succeeded and keeps other failed changes", () => {
  const tracker = new FailedChangeTracker();
  tracker.record(keysForLineChanges([{ index: 0, vi: "A" }]), "Chỉ đọc");
  tracker.record(keysForLineChanges([{ index: 2, voice: "mai" }]), "Chỉ đọc");
  assert.equal(tracker.size(), 2);
  assert.equal(tracker.summaryKind(), "line");

  // Retrying line 0 succeeds -> only line:0:vi is cleared; line:2:voice stays.
  tracker.clearKeys(keysForLineChanges([{ index: 0, vi: "A" }]).map((k) => k.key));
  assert.equal(tracker.size(), 1);
  assert.equal(tracker.summaryKind(), "other");

  // Fixing line 2 voice clears the remaining entry -> nothing lost.
  tracker.clearKeys(keysForLineChanges([{ index: 2, voice: "lan" }]).map((k) => k.key));
  assert.equal(tracker.hasAny(), false);
  assert.equal(tracker.lastMessage(), null);
});

test("finalizeSaveAll succeeds immediately once retry clears the only failed key", () => {
  const tracker = new FailedChangeTracker();
  const key = keysForLineChanges([{ index: 0, vi: "Mới" }]);

  // First close attempt fails; blur also fails with the same key.
  tracker.record(key, "Không ghi được");
  tracker.record(key, "Không ghi được");
  const first = finalizeSaveAll({ ok: false, lines: [1], message: null, canRetry: true }, tracker);
  assert.deepEqual(first, {
    ok: false,
    lines: [1],
    message: "Không ghi được",
    canRetry: true,
    priorFailureKind: undefined,
  });

  // Disk recovers; retry saves line 0 and clears its key before finalizeSaveAll runs.
  tracker.clearKeys(key.map((k) => k.key));
  assert.deepEqual(finalizeSaveAll({ ok: true }, tracker), { ok: true });
});

test("finalizeSaveAll sets canRetry false for prior lost edits even if another field is still mounted, and preserves prior failure across retries", () => {
  const tracker = new FailedChangeTracker();
  const line1Key = keysForLineChanges([{ index: 0, vi: "Câu 1" }]);
  const line2Key = keysForLineChanges([{ index: 1, vi: "Câu 2" }]);

  // Line 1 Enter failed and its field unmounted.
  tracker.record(line1Key, "Ổ đầy");

  // Scenario A: Line 2 saves fine on close, even though React has not yet unregistered line 2.
  const stillMountedLine2 = registerTyped({ line: 2, save: async () => true });
  try {
    assert.equal(hasTypedText(), true);
    const result = finalizeSaveAll({ ok: true }, tracker);
    assert.deepEqual(result, {
      ok: false,
      lines: [],
      message: "Ổ đầy",
      canRetry: false,
      priorFailureKind: "line",
    });
  } finally {
    stillMountedLine2();
  }

  // Scenario B: Both line 1 (prior lost) and line 2 (dirty) failed -> retry fixes line 2, then line 1 is still reported.
  tracker.record(line1Key, "Lỗi câu 1");
  tracker.record(line2Key, "Lỗi câu 2");
  const whileBothFailed = finalizeSaveAll({ ok: false, lines: [2], message: null, canRetry: true }, tracker);
  assert.equal(whileBothFailed.ok, false);
  if (!whileBothFailed.ok) {
    assert.equal(whileBothFailed.canRetry, true);
    assert.deepEqual(whileBothFailed.lines, [2]);
  }
  // Retry succeeds on line 2 and clears only line 2's key.
  tracker.clearKeys(line2Key.map((k) => k.key));
  const afterLine2Retry = finalizeSaveAll({ ok: true }, tracker);
  assert.deepEqual(afterLine2Retry, {
    ok: false,
    lines: [],
    message: "Lỗi câu 1",
    canRetry: false,
    priorFailureKind: "line",
  });
  // Prior failure stays tracked until the dialog is actually shown.
  assert.equal(tracker.hasAny(), true);
  acknowledgeSaveFailure(afterLine2Retry);
  // After the dialog has been presented once, tracker is cleared so the user is not trapped forever after staying.
  assert.deepEqual(finalizeSaveAll({ ok: true }, tracker), { ok: true });
});

test("reconcileSavedText preserves unsaved text on external changes and ignores stale replies while a newer save is in flight", () => {
  // Clean field always follows saved updates.
  assert.deepEqual(
    reconcileSavedText({ current: "Bản cũ", before: "Bản cũ", saved: "Bản mới" }),
    { text: "Bản mới", sent: "Bản mới" },
  );
  // Dirty field holding failed edits is NOT overwritten by bulk replace, undo, or voice changes.
  assert.deepEqual(
    reconcileSavedText({ current: "Pete gặp Pete QUAN TRONG", before: "Pete gặp Pete", saved: "Bob gặp Bob" }),
    { text: "Pete gặp Pete QUAN TRONG", sent: "Bob gặp Bob" },
  );
  // Stale reply from an earlier save arriving while a newer save is in flight leaves both text and sent intact.
  assert.deepEqual(
    reconcileSavedText({
      current: "MOT HAI",
      before: "MOT HAI",
      saved: "MOT",
      inFlightText: "MOT HAI",
    }),
    { text: "MOT HAI", sent: "MOT HAI" },
  );
  // Reply matching the active in-flight save advances baseline while keeping anything typed since.
  assert.deepEqual(
    reconcileSavedText({
      current: "MOT HAI BA",
      before: "MOT HAI",
      saved: "MOT HAI",
      inFlightText: "MOT HAI",
    }),
    { text: "MOT HAI BA", sent: "MOT HAI" },
  );
});

test("prepareFieldSave keeps trailing spaces in focused fields while sending trimmed text", () => {
  assert.deepEqual(
    prepareFieldSave({ current: "MOT HAI ", sent: "MOT", oneLine: false, focused: true }),
    { toSend: "MOT HAI", screenText: "MOT HAI " },
  );
  assert.deepEqual(
    prepareFieldSave({ current: "  MOT HAI  ", sent: "MOT", oneLine: false, focused: false }),
    { toSend: "MOT HAI", screenText: "MOT HAI" },
  );
  assert.deepEqual(
    prepareFieldSave({ current: "  ", sent: "Gốc", oneLine: true, focused: true }),
    { toSend: "Gốc", screenText: "  " },
  );
  assert.deepEqual(
    prepareFieldSave({ current: "  ", sent: "Gốc", oneLine: true, focused: false }),
    { toSend: "Gốc", screenText: "Gốc" },
  );
});

test("bulk replace keys never clear an unrecovered manual typing failure on the same line", () => {
  const tracker = new FailedChangeTracker();
  const manualKey = keysForLineChanges([{ index: 1, vi: "Pete QUAN TRONG" }]);
  const swapKeys = keysForTextSwaps([{ index: 1 }]);

  tracker.record(manualKey, "Chỉ đọc");
  // Bulk replace succeeds on line 2 (index 1) and clears only its own swap key.
  tracker.clearKeys(swapKeys.map((spec) => spec.key));
  assert.equal(tracker.hasAny(), true);
  assert.equal(tracker.summaryKind(), "line");

  // A failed bulk replace is still tracked and cleared when a later bulk replace succeeds.
  tracker.record(swapKeys, "Lỗi ghi thay thế");
  assert.equal(tracker.size(), 2);
  tracker.clearKeys(swapKeys.map((spec) => spec.key));
  assert.equal(tracker.size(), 1);
  assert.equal(tracker.hasAny(), true);
});

test("notifyFieldSaved updates only sibling editors for the same line and field", () => {
  const events: string[] = [];
  const focusEntry = {
    line: 2,
    field: "vi" as const,
    fieldKey: "line:1:vi",
    save: async () => true,
    onSiblingSaved: (text: string) => events.push(`focus:${text}`),
  };
  const listEntry = {
    line: 2,
    field: "vi" as const,
    fieldKey: "line:1:vi",
    save: async () => true,
    onSiblingSaved: (text: string) => events.push(`list:${text}`),
  };
  const originalEntry = {
    line: 2,
    field: "en" as const,
    fieldKey: "line:1:en",
    save: async () => true,
    onSiblingSaved: (text: string) => events.push(`en:${text}`),
  };
  const otherLineEntry = {
    line: 3,
    field: "vi" as const,
    fieldKey: "line:2:vi",
    save: async () => true,
    onSiblingSaved: (text: string) => events.push(`line3:${text}`),
  };

  const offFocus = registerTyped(focusEntry);
  const offList = registerTyped(listEntry);
  const offOriginal = registerTyped(originalEntry);
  const offOther = registerTyped(otherLineEntry);

  try {
    // Re-typing and saving in the list row clears stale text in the focus box, without touching itself or other fields.
    notifyFieldSaved("line:1:vi", "Bản mới đúng", listEntry);
    assert.deepEqual(events, ["focus:Bản mới đúng"]);
  } finally {
    offFocus();
    offList();
    offOriginal();
    offOther();
  }
});

test("prior failures remain tracked when a close pass times out before showing the prior-failure dialog", async () => {
  const tracker = new FailedChangeTracker();
  tracker.record(keysForLineChanges([{ index: 0, vi: "Câu 1 mất" }]), "Ổ đầy");
  const slowLine2 = deferred<boolean>();

  const offLine2 = registerTyped({
    line: 2,
    field: "vi",
    fieldKey: "line:1:vi",
    save: () => slowLine2.promise,
  });
  const offBeforeClose = onBeforeClose(async () => {
    const typedResult = await saveTyped();
    return finalizeSaveAll(typedResult, tracker);
  });

  try {
    // First close times out while line 2 is still saving.
    const first = await saveBeforeCloseWithTimeout(25);
    assert.equal(first.ok, false);
    if (!first.ok) {
      assert.equal(first.canRetry, true);
      assert.deepEqual(first.lines, [2]);
      assert.deepEqual(first.failedFields, [{ line: 2, field: "vi" }]);
    }
    // Line 2 eventually finishes after the timeout already returned; tracker must still remember line 1.
    slowLine2.resolve(true);
    offLine2();
    await new Promise((resolve) => setTimeout(resolve, 10));
    assert.equal(tracker.hasAny(), true);

    // Next close attempt still surfaces the lost edit on line 1.
    const second = await saveBeforeCloseWithTimeout(200);
    assert.deepEqual(second, {
      ok: false,
      lines: [],
      message: "Ổ đầy",
      canRetry: false,
      priorFailureKind: "line",
    });
    // Only once the dialog has been shown does acknowledgement clear the tracker.
    acknowledgeSaveFailure(second);
    assert.equal(tracker.hasAny(), false);
    assert.deepEqual(await saveBeforeCloseWithTimeout(200), { ok: true });
  } finally {
    offLine2();
    offBeforeClose();
  }
});

test("saveTyped reports exact failed line fields so focus returns to the right field during review", async () => {
  const offVi = registerTyped({
    line: 2,
    field: "vi",
    fieldKey: "line:1:vi",
    save: async () => false,
  });
  const offEn = registerTyped({
    line: 1,
    field: "en",
    fieldKey: "line:0:en",
    save: async () => false,
  });
  try {
    assert.deepEqual(registeredTypedFields(), [
      { line: 1, field: "en" },
      { line: 2, field: "vi" },
    ]);
    const result = await saveTyped();
    assert.deepEqual(result, {
      ok: false,
      lines: [1, 2],
      message: null,
      canRetry: true,
      failedFields: [
        { line: 1, field: "en" },
        { line: 2, field: "vi" },
      ],
    });
  } finally {
    offVi();
    offEn();
  }
});

test("notifyFieldDiscarded clears failed change only when no sibling editor still holds unsaved text", () => {
  const tracker = new FailedChangeTracker();
  tracker.record(keysForLineChanges([{ index: 0, vi: "Sai" }]), "Chỉ đọc");
  tracker.record(keysForLineChanges([{ index: 1, vi: "Câu khác" }]), "Chỉ đọc");
  const offListener = onFieldDiscarded((key) => tracker.clearKeys([key]));

  const focusEntry = { line: 1, field: "vi" as const, fieldKey: "line:0:vi", save: async () => false };
  const listEntry = { line: 1, field: "vi" as const, fieldKey: "line:0:vi", save: async () => false };
  const offFocus = registerTyped(focusEntry);
  const offList = registerTyped(listEntry);

  try {
    // Discarding one editor while its sibling still holds unsaved edits keeps the failure record.
    notifyFieldDiscarded("line:0:vi", focusEntry);
    assert.equal(tracker.size(), 2);

    // Once the sibling is gone too, discarding clears only line:0:vi and keeps line:1:vi.
    offList();
    notifyFieldDiscarded("line:0:vi", focusEntry);
    assert.equal(tracker.size(), 1);
    assert.equal(tracker.hasAny(), true);
  } finally {
    offFocus();
    offList();
    offListener();
  }
});

test("saveBeforeCloseWithTimeout keeps saving text typed while an earlier pass is in flight", async () => {
  let screenText = "MOT";
  let lastSaved = "";
  const stored: string[] = [];
  const firstGate = deferred<void>();

  const off = registerTyped({
    line: 1,
    needsSave: () => screenText !== lastSaved,
    save: async () => {
      const sending = screenText;
      if (stored.length === 0) {
        // Simulate user typing more while the first save is in flight.
        screenText = "MOT HAI";
        await firstGate.promise;
      }
      lastSaved = sending;
      stored.push(sending);
      return true;
    },
  });

  try {
    const closing = saveBeforeCloseWithTimeout(500);
    firstGate.resolve();
    const result = await closing;
    assert.deepEqual(result, { ok: true });
    assert.deepEqual(stored, ["MOT", "MOT HAI"]);
    assert.equal(hasPendingTyped(), false);
  } finally {
    off();
  }
});

test("saveBeforeCloseWithTimeout does not reuse a stale pre-existing save started before Esc and new typing", async () => {
  let screenText = "FIRST";
  let lastSaved = "";
  const stored: string[] = [];
  const slowFirst = deferred<void>();

  const off = registerTyped({
    line: 3,
    needsSave: () => screenText !== lastSaved,
    save: async () => {
      const sending = screenText;
      if (stored.length === 0) await slowFirst.promise;
      lastSaved = sending;
      stored.push(sending);
      return true;
    },
  });

  try {
    // First close attempt times out while slowFirst is still running.
    const timedOut = await saveBeforeCloseWithTimeout(25);
    assert.equal(timedOut.ok, false);
    if (!timedOut.ok) {
      assert.equal(timedOut.canRetry, true);
      assert.deepEqual(timedOut.lines, [3]);
    }

    // User presses Esc, types more, and clicks X again while slowFirst is STILL running.
    screenText = "FIRST SECOND";
    const secondClose = saveBeforeCloseWithTimeout(500);
    slowFirst.resolve();

    const secondResult = await secondClose;
    assert.deepEqual(secondResult, { ok: true });
    assert.deepEqual(stored, ["FIRST", "FIRST SECOND"]);
  } finally {
    off();
  }
});

test("describeCloseFailure uses non-line wording for options/voice failures and line wording for line edits", () => {
  assert.equal(
    describeCloseFailure("close", [], false, "other"),
    "Một thay đổi trước đó chưa lưu được. Bạn có thể ở lại để sửa lại câu đó, hoặc đóng và bỏ phần sửa đó.",
  );
  assert.equal(
    describeCloseFailure("update", [], false, "other"),
    "Một thay đổi trước đó chưa lưu được. Bạn có thể ở lại để sửa lại câu đó, hoặc cập nhật và bỏ phần sửa đó.",
  );
  assert.equal(
    describeCloseFailure("close", [], false, "line"),
    "Một câu sửa trước đó chưa lưu được. Bạn có thể ở lại để sửa lại câu đó, hoặc đóng và bỏ phần sửa đó.",
  );
  assert.equal(
    describeCloseFailure("close", [14], true, "line"),
    "Câu số #14 chưa lưu được xuống máy nên đóng lúc này sẽ mất phần chữ vừa gõ.",
  );
  assert.equal(
    describeCloseFailure("update", [2, 7], true, "line"),
    "Các câu số #2, #7 chưa lưu được xuống máy nên cập nhật lúc này sẽ mất phần chữ vừa gõ.",
  );
});

test("confirmBeforeUpdate delegates to registered guard, respects false rejection, and ignores stale unregister", async () => {
  const offFail = registerTyped({
    line: 5,
    save: async () => false,
  });
  try {
    assert.equal(await confirmBeforeUpdate(), false);
  } finally {
    offFail();
  }

  let asked = 0;
  const offFirst = registerUpdateGuard(async () => {
    asked++;
    return false;
  });
  const offSecond = registerUpdateGuard(async () => {
    asked += 10;
    return true;
  });
  try {
    // Unregistering the superseded first guard must not remove the active second guard.
    offFirst();
    assert.equal(await confirmBeforeUpdate(), true);
    assert.equal(asked, 10);
  } finally {
    offSecond();
  }

  const offReject = registerUpdateGuard(async () => false);
  try {
    assert.equal(await confirmBeforeUpdate(), false);
  } finally {
    offReject();
  }

  assert.equal(await confirmBeforeUpdate(), true);
});

test("sibling editors with unsaved failed edits keep the newer text across both typing orders on close and retry", async (t) => {
  type OrderCase = {
    name: string;
    firstRole: "focus" | "list";
    firstText: string;
    secondText: string;
    withRetry: boolean;
  };

  const cases: OrderCase[] = [
    {
      name: "focus typed first then list, close directly after disk recovers",
      firstRole: "focus",
      firstText: "Bản cũ ở ô lớn",
      secondText: "Bản mới ở danh sách",
      withRetry: false,
    },
    {
      name: "list typed first then focus, close directly after disk recovers",
      firstRole: "list",
      firstText: "Bản cũ ở danh sách",
      secondText: "Bản mới ở ô lớn",
      withRetry: false,
    },
    {
      name: "focus typed first then list, fail on close then retry",
      firstRole: "focus",
      firstText: "Bản cũ ở ô lớn",
      secondText: "Bản mới ở danh sách",
      withRetry: true,
    },
    {
      name: "list typed first then focus, fail on close then retry",
      firstRole: "list",
      firstText: "Bản cũ ở danh sách",
      secondText: "Bản mới ở ô lớn",
      withRetry: true,
    },
  ];

  for (const tc of cases) {
    await t.test(tc.name, async () => {
      let diskText = "Bản gốc ban đầu";
      let failWrites = true;
      let editCounter = 0;
      const tracker = new FailedChangeTracker();
      const fieldKey = "line:0:vi";
      const changeSpecs = keysForLineChanges([{ index: 0, vi: "x" }]);

      const makeEditor = () => {
        let text = diskText;
        let sent = diskText;
        let editedAt = 0;
        let entry: Parameters<typeof registerTyped>[0];

        const store = async (next: string): Promise<boolean> => {
          if (failWrites) {
            tracker.record(changeSpecs, "Tệp chỉ đọc");
            return false;
          }
          diskText = next;
          tracker.clearKeys(changeSpecs.map((spec) => spec.key));
          return true;
        };

        entry = {
          line: 1,
          field: "vi",
          fieldKey,
          lastEditOrder: () => editedAt,
          needsSave: () => text.trim() !== sent,
          onSiblingSaved: (savedText: string) => {
            sent = savedText;
            text = savedText;
          },
          save: async () => {
            const next = text.trim();
            if (next === sent) return true;
            const snapshotOrder = editedAt;
            sent = next;
            const stored = await store(next);
            if (stored) {
              notifyFieldSaved(fieldKey, next, entry, snapshotOrder);
            } else {
              sent = diskText;
            }
            return stored;
          },
        };

        let off: (() => void) | null = null;
        return {
          type: (value: string) => {
            text = value;
            editedAt = ++editCounter;
            if (off === null) off = registerTyped(entry);
          },
          blurSave: () => entry.save(),
          readText: () => text,
          cleanup: () => {
            off?.();
            off = null;
          },
        };
      };

      const focusBox = makeEditor();
      const listBox = makeEditor();
      const first = tc.firstRole === "focus" ? focusBox : listBox;
      const second = tc.firstRole === "focus" ? listBox : focusBox;
      const offBeforeClose = onBeforeClose(async () => finalizeSaveAll(await saveTyped(), tracker));

      try {
        // User edits the first editor and blurs -> save fails.
        first.type(tc.firstText);
        assert.equal(await first.blurSave(), false);
        // User edits the sibling editor for the same line and blurs -> save also fails.
        second.type(tc.secondText);
        assert.equal(await second.blurSave(), false);

        if (tc.withRetry) {
          // User clicks close while writes still fail -> close dialog offers retry.
          const failedClose = await saveBeforeCloseWithTimeout(200);
          assert.equal(failedClose.ok, false);
          if (!failedClose.ok) {
            assert.equal(failedClose.canRetry, true);
            assert.deepEqual(failedClose.lines, [1]);
          }
          assert.equal(diskText, "Bản gốc ban đầu");
        }

        // Disk becomes writable again; user closes or clicks retry.
        failWrites = false;
        const savedClose = await saveBeforeCloseWithTimeout(200);
        assert.deepEqual(savedClose, { ok: true });
        assert.equal(diskText, tc.secondText);
        assert.equal(tracker.hasAny(), false);
        assert.equal(focusBox.readText(), tc.secondText);
        assert.equal(listBox.readText(), tc.secondText);
      } finally {
        offBeforeClose();
        focusBox.cleanup();
        listBox.cleanup();
      }
    });
  }
});

test("sibling editors keep the latest edit when editing back and forth three times before saving", async () => {
  let diskText = "Bản gốc";
  let failWrites = true;
  let editCounter = 0;
  const fieldKey = "line:0:vi";

  const makeEditor = () => {
    let text = diskText;
    let sent = diskText;
    let editedAt = 0;
    let entry: Parameters<typeof registerTyped>[0];

    entry = {
      line: 1,
      field: "vi",
      fieldKey,
      lastEditOrder: () => editedAt,
      needsSave: () => text.trim() !== sent,
      onSiblingSaved: (savedText: string) => {
        sent = savedText;
        text = savedText;
      },
      save: async () => {
        const next = text.trim();
        if (next === sent) return true;
        const snapshotOrder = editedAt;
        sent = next;
        if (failWrites) {
          sent = diskText;
          return false;
        }
        diskText = next;
        notifyFieldSaved(fieldKey, next, entry, snapshotOrder);
        return true;
      },
    };

    let off: (() => void) | null = null;
    return {
      type: (value: string) => {
        text = value;
        editedAt = ++editCounter;
        if (off === null) off = registerTyped(entry);
      },
      blurSave: () => entry.save(),
      readText: () => text,
      cleanup: () => {
        off?.();
        off = null;
      },
    };
  };

  const focusBox = makeEditor();
  const listBox = makeEditor();

  try {
    focusBox.type("Lần 1 ở ô lớn");
    assert.equal(await focusBox.blurSave(), false);
    listBox.type("Lần 2 ở danh sách");
    assert.equal(await listBox.blurSave(), false);
    focusBox.type("Lần 3 mới nhất ở ô lớn");
    assert.equal(await focusBox.blurSave(), false);

    failWrites = false;
    assert.deepEqual(await saveBeforeCloseWithTimeout(200), { ok: true });
    assert.equal(diskText, "Lần 3 mới nhất ở ô lớn");
    assert.equal(focusBox.readText(), "Lần 3 mới nhất ở ô lớn");
    assert.equal(listBox.readText(), "Lần 3 mới nhất ở ô lớn");
  } finally {
    focusBox.cleanup();
    listBox.cleanup();
  }
});

test("notifyFieldSaved ignores older saves for newer sibling edits and updates older siblings for newer saves", () => {
  const events: string[] = [];
  let focusOrder = 1;
  let listOrder = 2;

  const focusEntry = {
    line: 1,
    field: "vi" as const,
    fieldKey: "line:0:vi",
    lastEditOrder: () => focusOrder,
    save: async () => true,
    onSiblingSaved: (text: string) => events.push(`focus:${text}`),
  };
  const listEntry = {
    line: 1,
    field: "vi" as const,
    fieldKey: "line:0:vi",
    lastEditOrder: () => listOrder,
    save: async () => true,
    onSiblingSaved: (text: string) => events.push(`list:${text}`),
  };

  const offFocus = registerTyped(focusEntry);
  const offList = registerTyped(listEntry);

  try {
    // Older focus edit saving must not overwrite newer list edit.
    notifyFieldSaved("line:0:vi", "Bản cũ", focusEntry);
    assert.deepEqual(events, []);

    // Newer list edit saving updates older focus edit.
    notifyFieldSaved("line:0:vi", "Bản mới", listEntry);
    assert.deepEqual(events, ["focus:Bản mới"]);

    // Explicit saved edit order older than sibling is also ignored even if sender was edited again mid-save.
    focusOrder = 3;
    notifyFieldSaved("line:0:vi", "Bản chụp cũ", focusEntry, 1);
    assert.deepEqual(events, ["focus:Bản mới"]);

    // Equal edit order (e.g. unedited baseline 0) must not overwrite the sibling either.
    notifyFieldSaved("line:0:vi", "Bản bằng thứ tự", focusEntry, listOrder);
    assert.deepEqual(events, ["focus:Bản mới"]);
  } finally {
    offFocus();
    offList();
  }
});

test("nextEditOrder returns strictly increasing numbers across calls", () => {
  const first = nextEditOrder();
  const second = nextEditOrder();
  const third = nextEditOrder();
  assert.ok(second > first);
  assert.ok(third > second);
});

for (const place of ["still open", "already closed"] as const) {
  test(`the newer text of a line stays last when its save still runs at closing and its field is ${place}`, async () => {
    const written: string[] = [];
    // Writes one after the other, like the project does.
    let running: Promise<unknown> = Promise.resolve();
    const write = (text: string, until?: Promise<void>) => {
      const next = running.then(async () => {
        await until;
        written.push(text);
        return true;
      });
      running = next;
      return next;
    };

    // The older text could not be saved before, so its field still holds it.
    let older: string | null = "older";
    let savingOlder = false;
    const offOlder = registerTyped({
      line: 1,
      field: "vi",
      fieldKey: "line:0:vi",
      lastEditOrder: () => 1,
      needsSave: () => older !== null,
      onSiblingSaved: () => {
        if (!savingOlder) older = null;
      },
      save: async () => {
        if (older === null) return true;
        savingOlder = true;
        const stored = await write(older);
        savingOlder = false;
        older = null;
        return stored;
      },
    });

    const disk = deferred<void>();
    // Tells the other field a moment after the write itself ended, like `useSavedText`.
    const newer = Promise.resolve()
      .then(() => write("newer", disk.promise))
      .then((stored) => {
        notifyFieldSaved("line:0:vi", "newer", undefined, 2);
        return stored;
      });
    await Promise.resolve();
    const offNewer = place === "still open" ? registerTyped({ line: 1, field: "vi", fieldKey: "line:0:vi", lastEditOrder: () => 2, save: () => newer }) : () => {};

    try {
      const closing = saveTypedInOrder(() => running);
      setTimeout(disk.resolve, 20);
      assert.deepEqual(await closing, { ok: true });
      assert.deepEqual(written, ["newer"]);
    } finally {
      offOlder();
      offNewer();
    }
  });
}
