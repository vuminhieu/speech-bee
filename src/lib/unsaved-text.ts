/**
 * App-wide registry for unsaved text fields, failed-change tracking, before-close save hooks,
 * and pre-update confirmation.
 * Singleton module like `src/lib/playback.ts`: `useSavedText` registers dirty fields,
 * `useDubbing` registers `saveAll` via `onBeforeClose`, and `useCloseGuard` / `useUpdates`
 * flush everything through `saveBeforeCloseWithTimeout` / `confirmBeforeUpdate`.
 */

/** Maximum time to wait for a save before asking the user what to do. */
export const SAVE_TIMEOUT_MS = 5000;

/** Whether a failed save belonged to a line text edit or another project change (options, voice, etc.). */
export type FailedChangeKind = "line" | "other";

/** Which editable text field on a subtitle line an editor targets. */
export type LineTextField = "vi" | "en";

export interface FailedLineField {
  line: number;
  field: LineTextField;
}

export interface FailedChangeSpec {
  key: string;
  kind: FailedChangeKind;
}

/** Result of saving pending text before closing or updating the app. */
export type SaveResult =
  | { ok: true }
  | {
      ok: false;
      /** 1-based line numbers of currently mounted dirty fields that failed to save, sorted and deduplicated. */
      lines: number[];
      /** Error detail if known, otherwise null. */
      message: string | null;
      /** True only when at least one dirty field failed in this save pass and can be retried. */
      canRetry: boolean;
      /** Kind of unrecovered prior failure when `canRetry` is false ("line" vs "other"). */
      priorFailureKind?: FailedChangeKind;
      /** Exact line+field pairs that failed when registered with a field kind, sorted by line. */
      failedFields?: FailedLineField[];
    };

/** One text field that currently holds unsaved user edits or an in-flight save differing from screen text. */
export interface TypedEntry {
  /** 1-based line number shown to the user (e.g. `index + 1`). Omit if not tied to a numbered line. */
  line?: number;
  /** Which text field of the line this entry edits ("vi" or "en"), used for focus restoration. */
  field?: LineTextField;
  /** Stable target key shared by sibling editors for the same line+field (e.g. `line:0:vi`). */
  fieldKey?: string;
  /** Monotonic order of this field's latest user edit, so older saves never discard newer sibling edits. */
  lastEditOrder?: () => number;
  /** Returns true while this field still has text differing from its last finished save or an in-flight save. */
  needsSave?: () => boolean;
  /** Saves the field's pending text. Resolves to true when stored, false on failure. */
  save: () => Promise<boolean>;
  /** Called directly when another editor for the same `fieldKey` saves newer text successfully. */
  onSiblingSaved?: (savedText: string) => void;
}

/** Close-time saver registered by a screen/hook (e.g. `useDubbing.saveAll`). */
export type BeforeCloseSaver = () => Promise<SaveResult>;

/** Pre-update guard registered by `useCloseGuard` to flush unsaved text and prompt on failure. */
export type UpdateGuard = () => Promise<boolean>;

/** Tracks failed typed changes keyed by target (line+field or settings) so succeeding later clears only that key. */
export class FailedChangeTracker {
  private readonly items = new Map<string, { kind: FailedChangeKind; message: string }>();

  record(specs: readonly FailedChangeSpec[], message: string): void {
    const entries: readonly FailedChangeSpec[] = specs.length > 0 ? specs : [{ key: "other", kind: "other" }];
    for (const spec of entries) {
      // Delete and re-insert so iteration order reflects the most recent failure last.
      this.items.delete(spec.key);
      this.items.set(spec.key, { kind: spec.kind, message });
    }
  }

  clearKeys(keys: readonly string[]): void {
    for (const key of keys) {
      this.items.delete(key);
    }
  }

  clear(): void {
    this.items.clear();
  }

  hasAny(): boolean {
    return this.items.size > 0;
  }

  size(): number {
    return this.items.size;
  }

  lastMessage(): string | null {
    let last: string | null = null;
    for (const item of this.items.values()) {
      last = item.message;
    }
    return last;
  }

  /** Returns `"line"` if any unrecovered failure was a line text edit, otherwise `"other"`. */
  summaryKind(): FailedChangeKind {
    for (const item of this.items.values()) {
      if (item.kind === "line") return "line";
    }
    return "other";
  }
}

/** Builds failure-tracking keys for one batch of `LineChange` items. */
export function keysForLineChanges(
  changes: readonly { index: number; vi?: unknown; en?: unknown; skip?: unknown; voice?: unknown; emotion?: unknown }[],
): FailedChangeSpec[] {
  const specs: FailedChangeSpec[] = [];
  for (const change of changes) {
    if (change.vi !== undefined) specs.push({ key: `line:${change.index}:vi`, kind: "line" });
    if (change.en !== undefined) specs.push({ key: `line:${change.index}:en`, kind: "line" });
    if (change.skip !== undefined) specs.push({ key: `line:${change.index}:skip`, kind: "other" });
    if (change.voice !== undefined) specs.push({ key: `line:${change.index}:voice`, kind: "other" });
    if (change.emotion !== undefined) specs.push({ key: `line:${change.index}:emotion`, kind: "other" });
  }
  return specs;
}

/**
 * Builds failure-tracking keys for bulk Find & Replace or undo swaps.
 * Uses a separate `swap:` namespace so bulk operations never clear an unrecovered manual typing failure (`line:`).
 */
export function keysForTextSwaps(swaps: readonly { index: number }[]): FailedChangeSpec[] {
  return swaps.map((swap) => ({ key: `swap:${swap.index}:vi`, kind: "line" }));
}

/** Cleanup callbacks bound to specific `SaveResult` instances, invoked only once a dialog is actually displayed. */
const failureAcknowledgements = new WeakMap<SaveResult, () => void>();

function attachAcknowledge(result: SaveResult, ack: () => void): SaveResult {
  failureAcknowledgements.set(result, ack);
  return result;
}

/**
 * Clears unrecovered prior failure records associated with `result` once its failure dialog has been shown.
 * Must NOT be called when a close/update save timed out or was superseded before displaying the dialog.
 */
export function acknowledgeSaveFailure(result: SaveResult): void {
  const ack = failureAcknowledgements.get(result);
  if (ack) {
    failureAcknowledgements.delete(result);
    ack();
  }
}

/**
 * Combines the result of flushing dirty text fields (`typedResult`) with any still-unrecovered prior failures
 * tracked by `useDubbing`. Keeps unrecovered prior failures intact until the non-retryable dialog is actually shown
 * via `acknowledgeSaveFailure`, so timeouts or cancelled saves never drop the warning for the next close attempt.
 */
export function finalizeSaveAll(typedResult: SaveResult, tracker: FailedChangeTracker): SaveResult {
  if (!typedResult.ok) {
    const combined: SaveResult = {
      ok: false,
      lines: typedResult.lines,
      message: typedResult.message ?? tracker.lastMessage(),
      canRetry: typedResult.canRetry,
      priorFailureKind: typedResult.priorFailureKind,
      ...(typedResult.failedFields ? { failedFields: typedResult.failedFields } : {}),
    };
    return combined;
  }
  if (tracker.hasAny()) {
    const priorFailureKind = tracker.summaryKind();
    const message = tracker.lastMessage();
    return attachAcknowledge(
      {
        ok: false,
        lines: [],
        message,
        canRetry: false,
        priorFailureKind,
      },
      () => tracker.clear(),
    );
  }
  return { ok: true };
}

/**
 * Reconciles a field's screen text and `sent` baseline when `saved` updates from the project:
 * - While a save with different text is still in flight, ignore a stale response from an earlier pass.
 * - Otherwise advance `sent` to `saved`, adopting `saved` on screen only if the field was clean (`current === before`).
 *   Unsaved text is preserved across external changes (bulk replace, undo, voice change); sibling editors clear
 *   stale failed text directly through `notifyFieldSaved`.
 */
export function reconcileSavedText(input: {
  current: string;
  before: string;
  saved: string;
  inFlightText?: string | null;
}): { text: string; sent: string } {
  const { current, before, saved, inFlightText = null } = input;
  if (inFlightText !== null && inFlightText !== saved) {
    return { text: current, sent: before };
  }
  return {
    text: current === before ? saved : current,
    sent: saved,
  };
}

/**
 * Computes the trimmed text to send to storage and the text to keep on screen during a save.
 * While the field has focus, screen text is kept intact so trailing spaces are not stripped mid-typing.
 */
export function prepareFieldSave(input: {
  current: string;
  sent: string;
  oneLine: boolean;
  focused: boolean;
}): { toSend: string; screenText: string } {
  const typed = input.current.trim();
  const toSend = input.oneLine ? typed.replace(/\s+/g, " ") || input.sent : typed;
  return {
    toSend,
    screenText: input.focused ? input.current : toSend,
  };
}

/** Builds the approved Vietnamese description for the close/update failure dialog. */
export function describeCloseFailure(
  reason: "close" | "update",
  lines: readonly number[],
  canRetry: boolean,
  priorFailureKind: FailedChangeKind = "line",
): string {
  if (!canRetry) {
    const lead = priorFailureKind === "other" ? "Một thay đổi trước đó chưa lưu được." : "Một câu sửa trước đó chưa lưu được.";
    return reason === "update"
      ? `${lead} Bạn có thể ở lại để sửa lại câu đó, hoặc cập nhật và bỏ phần sửa đó.`
      : `${lead} Bạn có thể ở lại để sửa lại câu đó, hoặc đóng và bỏ phần sửa đó.`;
  }

  const action = reason === "update" ? "cập nhật" : "đóng";

  if (lines.length === 1) {
    return `Câu số #${lines[0]} chưa lưu được xuống máy nên ${action} lúc này sẽ mất phần chữ vừa gõ.`;
  }

  if (lines.length > 1) {
    const list = lines.map((line) => `#${line}`).join(", ");
    return `Các câu số ${list} chưa lưu được xuống máy nên ${action} lúc này sẽ mất phần chữ vừa gõ.`;
  }

  return `Câu bạn đang sửa chưa lưu được xuống máy nên ${action} lúc này sẽ mất phần chữ vừa gõ.`;
}

const typedEntries = new Set<TypedEntry>();
const beforeCloseSavers = new Set<BeforeCloseSaver>();
const fieldDiscardedListeners = new Set<(fieldKey: string) => void>();
let updateGuard: UpdateGuard | null = null;
let editOrder = 0;

/** Returns a strictly increasing order number for user edits across sibling text fields. */
export function nextEditOrder(): number {
  return ++editOrder;
}

/** In-flight promises so a second call while saving returns the active run's result instead of a fake success. */
let inFlightTyped: Promise<SaveResult> | null = null;
let inFlightBeforeClose: Promise<SaveResult> | null = null;

function messageOf(error: unknown): string | null {
  if (error instanceof Error && error.message.trim()) return error.message.trim();
  if (typeof error === "string" && error.trim()) return error.trim();
  return null;
}

function normalizeLines(lines: Iterable<number>): number[] {
  const unique = new Set<number>();
  for (const line of lines) {
    if (Number.isInteger(line) && line > 0) unique.add(line);
  }
  return Array.from(unique).sort((a, b) => a - b);
}

function normalizeFailedFields(fields: Iterable<FailedLineField>): FailedLineField[] {
  const seen = new Set<string>();
  const unique: FailedLineField[] = [];
  for (const item of fields) {
    if (!Number.isInteger(item.line) || item.line <= 0) continue;
    const key = `${item.line}:${item.field}`;
    if (seen.has(key)) continue;
    seen.add(key);
    unique.push({ line: item.line, field: item.field });
  }
  return unique.sort((a, b) => a.line - b.line || a.field.localeCompare(b.field));
}

/**
 * Registers a dirty text field so it can be flushed before closing or updating.
 * Returns an idempotent unregister function (call on save, Esc restore, or unmount).
 */
export function registerTyped(entry: TypedEntry): () => void {
  typedEntries.add(entry);
  return () => {
    typedEntries.delete(entry);
  };
}

/**
 * Notifies sibling dirty editors for the exact same `fieldKey` (e.g. focus box and list row of the same line+field)
 * when the user re-typed and saved newer text in one of them, so the other drops its stale failed text.
 */
export function notifyFieldSaved(
  fieldKey: string,
  savedText: string,
  sender?: TypedEntry,
  senderEditOrder?: number,
): void {
  const savedOrder = senderEditOrder ?? sender?.lastEditOrder?.();
  for (const entry of Array.from(typedEntries)) {
    if (entry === sender) continue;
    if (entry.fieldKey !== fieldKey) continue;
    const siblingOrder = entry.lastEditOrder?.();
    if (savedOrder !== undefined && siblingOrder !== undefined && savedOrder <= siblingOrder) continue;
    entry.onSiblingSaved?.(savedText);
  }
}

/** Registers a listener invoked when the user explicitly discards unsaved text in a field (e.g. via Esc). */
export function onFieldDiscarded(listener: (fieldKey: string) => void): () => void {
  fieldDiscardedListeners.add(listener);
  return () => {
    fieldDiscardedListeners.delete(listener);
  };
}

/**
 * Notifies listeners that the user discarded unsaved edits for `fieldKey` (e.g. pressed Esc).
 * Skips clearing if another mounted editor for the same `fieldKey` still holds unsaved edits.
 */
export function notifyFieldDiscarded(fieldKey: string, sender?: TypedEntry): void {
  for (const entry of typedEntries) {
    if (entry !== sender && entry.fieldKey === fieldKey) return;
  }
  for (const listener of Array.from(fieldDiscardedListeners)) {
    listener(fieldKey);
  }
}

/** True while at least one text field has unsaved edits registered. */
export function hasTypedText(): boolean {
  return typedEntries.size > 0;
}

/** True while any registered field still has text differing from its last finished save or an active save. */
export function hasPendingTyped(): boolean {
  for (const entry of typedEntries) {
    if (entry.needsSave?.()) return true;
  }
  return false;
}

/** Sorted, deduplicated 1-based line numbers of currently registered dirty text fields. */
export function registeredTypedLines(): number[] {
  const lines: number[] = [];
  for (const entry of typedEntries) {
    if (entry.line !== undefined) lines.push(entry.line);
  }
  return normalizeLines(lines);
}

/** Sorted, deduplicated line+field pairs of currently registered dirty text fields. */
export function registeredTypedFields(): FailedLineField[] {
  const fields: FailedLineField[] = [];
  for (const entry of typedEntries) {
    if (entry.line !== undefined && entry.field !== undefined) {
      fields.push({ line: entry.line, field: entry.field });
    }
  }
  return normalizeFailedFields(fields);
}

/**
 * Saves every currently registered dirty text field.
 * If a save is already running, returns that in-flight promise instead of starting a duplicate or returning fake success.
 * Every field is attempted even if an earlier one fails, so as little work as possible is lost.
 */
export function saveTyped(): Promise<SaveResult> {
  if (inFlightTyped) return inFlightTyped;

  let finished = false;
  let run: Promise<SaveResult> | null = null;
  run = (async (): Promise<SaveResult> => {
    try {
      const snapshot = Array.from(typedEntries);
      let ok = true;
      const failedLines: number[] = [];
      const failedFields: FailedLineField[] = [];
      let message: string | null = null;

      for (const entry of snapshot) {
        // Skip an entry that became clean or was cancelled (e.g. Esc) while an earlier entry was saving.
        if (!typedEntries.has(entry)) continue;
        try {
          const stored = await entry.save();
          if (!stored) {
            ok = false;
            if (entry.line !== undefined) {
              failedLines.push(entry.line);
              if (entry.field !== undefined) failedFields.push({ line: entry.line, field: entry.field });
            }
          }
        } catch (error) {
          ok = false;
          if (entry.line !== undefined) {
            failedLines.push(entry.line);
            if (entry.field !== undefined) failedFields.push({ line: entry.line, field: entry.field });
          }
          if (message === null) message = messageOf(error);
        }
      }

      if (ok) return { ok: true };
      const normalizedFields = normalizeFailedFields(failedFields);
      return {
        ok: false,
        lines: normalizeLines(failedLines),
        message,
        canRetry: true,
        ...(normalizedFields.length > 0 ? { failedFields: normalizedFields } : {}),
      };
    } finally {
      finished = true;
      if (run !== null && inFlightTyped === run) inFlightTyped = null;
    }
  })();

  if (!finished) inFlightTyped = run;
  return run;
}

/**
 * Like `saveTyped`, but in order with the saves that already run: `running` returns the last of them.
 * One that is still running has to tell the other field of its line first, or that field would write its older text last.
 */
export async function saveTypedInOrder(running: () => Promise<unknown>): Promise<SaveResult> {
  await running();
  // The other field is told right after the save ends.
  await new Promise((resolve) => setTimeout(resolve));
  const result = await saveTyped();
  await running();
  return result;
}

/**
 * Registers a before-close saver (such as `useDubbing`'s `saveAll`).
 * Returns an unregister function for effect cleanup.
 */
export function onBeforeClose(save: BeforeCloseSaver): () => void {
  beforeCloseSavers.add(save);
  return () => {
    beforeCloseSavers.delete(save);
  };
}

/**
 * Flushes all unsaved text before closing or restarting for an app update.
 * Uses registered `onBeforeClose` savers when present, or falls back directly to `saveTyped`.
 * Concurrent calls share the same in-flight promise so saving never reports a false success.
 */
export function saveBeforeClose(): Promise<SaveResult> {
  if (inFlightBeforeClose) return inFlightBeforeClose;

  let finished = false;
  let run: Promise<SaveResult> | null = null;
  run = (async (): Promise<SaveResult> => {
    try {
      const savers = Array.from(beforeCloseSavers);
      if (savers.length === 0) return await saveTyped();

      let ok = true;
      let canRetry = false;
      let priorFailureKind: FailedChangeKind | undefined;
      const failedLines: number[] = [];
      const failedFields: FailedLineField[] = [];
      const acknowledgements: (() => void)[] = [];
      let message: string | null = null;

      for (const saver of savers) {
        if (!beforeCloseSavers.has(saver)) continue;
        try {
          const result = await saver();
          if (!result.ok) {
            ok = false;
            if (result.canRetry) canRetry = true;
            if (result.priorFailureKind === "line" || priorFailureKind === undefined) {
              priorFailureKind = result.priorFailureKind ?? priorFailureKind;
            }
            failedLines.push(...result.lines);
            if (result.failedFields) failedFields.push(...result.failedFields);
            if (message === null && result.message !== null) message = result.message;
            const ack = failureAcknowledgements.get(result);
            if (ack) acknowledgements.push(ack);
          }
        } catch (error) {
          ok = false;
          if (message === null) message = messageOf(error);
        }
      }

      if (ok) return { ok: true };
      const normalizedFields = normalizeFailedFields(failedFields);
      const merged: SaveResult = {
        ok: false,
        lines: normalizeLines(failedLines),
        message,
        canRetry,
        priorFailureKind,
        ...(normalizedFields.length > 0 ? { failedFields: normalizedFields } : {}),
      };
      // Only acknowledge prior failures when the dialog will actually show the non-retryable prior-failure prompt.
      if (!canRetry && acknowledgements.length > 0) {
        attachAcknowledge(merged, () => {
          for (const ack of acknowledgements) ack();
        });
      }
      return merged;
    } finally {
      finished = true;
      if (run !== null && inFlightBeforeClose === run) inFlightBeforeClose = null;
    }
  })();

  if (!finished) inFlightBeforeClose = run;
  return run;
}

/**
 * Runs a fresh before-close save pass (serialized behind any earlier in-flight pass so a new close attempt
 * never treats a stale pre-existing run as sufficient) and re-checks for newly typed edits until no dirty
 * fields remain or `timeoutMs` elapses. Clears the timer as soon as saving finishes.
 */
export function saveBeforeCloseWithTimeout(timeoutMs = SAVE_TIMEOUT_MS): Promise<SaveResult> {
  const deadline = Date.now() + timeoutMs;
  let timedOut = false;
  let timer: ReturnType<typeof setTimeout> | null = null;

  const makeTimeoutResult = (): SaveResult => {
    const canRetry = hasTypedText();
    const failedFields = registeredTypedFields();
    return {
      ok: false,
      lines: registeredTypedLines(),
      message: "Lưu quá lâu nên chưa chắc đã ghi xong.",
      canRetry,
      priorFailureKind: canRetry ? "line" : "other",
      ...(failedFields.length > 0 ? { failedFields } : {}),
    };
  };

  const timeout = new Promise<SaveResult>((resolve) => {
    timer = setTimeout(() => {
      timedOut = true;
      resolve(makeTimeoutResult());
    }, timeoutMs);
  });

  const run = (async (): Promise<SaveResult> => {
    // Wait behind any earlier pass started before this close request, then run a fresh pass.
    if (inFlightBeforeClose) {
      await inFlightBeforeClose.catch(() => {});
    }
    if (timedOut) return makeTimeoutResult();

    while (!timedOut) {
      const result = await saveBeforeClose();
      if (timedOut) return makeTimeoutResult();
      if (!result.ok) return result;
      if (!hasPendingTyped()) return { ok: true };
      if (Date.now() >= deadline) return makeTimeoutResult();
    }
    return makeTimeoutResult();
  })();

  return Promise.race([run, timeout]).finally(() => {
    if (timer !== null) clearTimeout(timer);
  });
}

/** Registers the UI guard invoked by `useUpdates` before restarting for an app update. */
export function registerUpdateGuard(guard: UpdateGuard): () => void {
  updateGuard = guard;
  return () => {
    if (updateGuard === guard) updateGuard = null;
  };
}

/**
 * Flushes unsaved edits before an app update restart (which exits directly without `CloseRequested`).
 * Resolves to `true` when safe to proceed (saved cleanly or user chose "Vẫn cập nhật"), `false` to stay.
 */
export async function confirmBeforeUpdate(): Promise<boolean> {
  if (updateGuard !== null) return updateGuard();
  const result = await saveBeforeCloseWithTimeout();
  return result.ok;
}
