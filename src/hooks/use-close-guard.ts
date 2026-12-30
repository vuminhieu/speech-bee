/**
 * Coordinates the Rust close guard (`src-tauri/src/closing.rs`) and app-update restarts
 * with unsaved text flushing (`src/lib/unsaved-text.ts`) and `CloseDialog`.
 */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  acknowledgeSaveFailure,
  type FailedChangeKind,
  type FailedLineField,
  registerUpdateGuard,
  SAVE_TIMEOUT_MS,
  saveBeforeCloseWithTimeout,
} from "@/lib/unsaved-text";

export type CloseReason = "close" | "update";

/** Delay before showing a visible "Đang lưu…" status when closing/updating waits on slow disk I/O. */
const SLOW_SAVE_HINT_MS = 500;

export interface CloseDialogState {
  open: boolean;
  reason: CloseReason;
  lines: number[];
  failedFields: FailedLineField[];
  message: string | null;
  canRetry: boolean;
  priorFailureKind: FailedChangeKind;
  saving: boolean;
  /** True when closing or updating has been waiting on saving for over half a second. */
  savingSlow: boolean;
  restoreFocusTo: HTMLElement | null;
  onRetry: () => void;
  onForce: () => void;
  onStay: () => void;
}

interface PendingDialog {
  reason: CloseReason;
  lines: number[];
  failedFields: FailedLineField[];
  message: string | null;
  canRetry: boolean;
  priorFailureKind: FailedChangeKind;
  saving: boolean;
  restoreFocusTo: HTMLElement | null;
}

const closeGuardReady = () => invoke<void>("close_guard_ready");
const closeHeard = () => invoke<void>("close_heard");
const closeApp = () => invoke<void>("close_app");
const revealWindow = () => invoke<void>("reveal_window");

function focusedElement(): HTMLElement | null {
  return typeof document !== "undefined" && document.activeElement instanceof HTMLElement
    ? document.activeElement
    : null;
}

/**
 * Listens for Rust `close-asked` events and registers the pre-update guard.
 * Returns props ready for `CloseDialogView`.
 */
export function useCloseGuard(): CloseDialogState {
  const [dialog, setDialog] = useState<PendingDialog | null>(null);
  const [savingSlow, setSavingSlow] = useState(false);
  const dialogRef = useRef<PendingDialog | null>(null);
  dialogRef.current = dialog;

  /** Monotonic generation counter so cancelled or superseded close/update saves are ignored. */
  const attemptRef = useRef(0);
  const closeInFlightRef = useRef(false);
  const updateInFlightRef = useRef(false);
  const updateResolveRef = useRef<((proceed: boolean) => void) | null>(null);
  const slowTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const clearSlowHint = useCallback(() => {
    if (slowTimerRef.current !== null) {
      clearTimeout(slowTimerRef.current);
      slowTimerRef.current = null;
    }
    setSavingSlow(false);
  }, []);

  const startSlowHint = useCallback(
    (myAttempt: number) => {
      clearSlowHint();
      slowTimerRef.current = setTimeout(() => {
        slowTimerRef.current = null;
        if (attemptRef.current === myAttempt) setSavingSlow(true);
      }, SLOW_SAVE_HINT_MS);
    },
    [clearSlowHint],
  );

  const settleUpdate = useCallback((proceed: boolean) => {
    const resolve = updateResolveRef.current;
    updateResolveRef.current = null;
    updateInFlightRef.current = false;
    resolve?.(proceed);
  }, []);

  const handleCloseAsked = useCallback(async () => {
    // Always acknowledge immediately so Rust's 3-second freeze fallback is cancelled.
    void closeHeard().catch(() => {});

    // Already handling a window close (saving or showing the close dialog): keep current state.
    if (closeInFlightRef.current || dialogRef.current?.reason === "close") {
      if (dialogRef.current?.reason === "close") void revealWindow().catch(() => {});
      return;
    }

    // If an update prompt or save was active, cancel it and take over with the close flow.
    if (updateInFlightRef.current || dialogRef.current?.reason === "update") {
      settleUpdate(false);
      setDialog(null);
    }

    const restoreFocusTo = focusedElement();
    const myAttempt = ++attemptRef.current;
    closeInFlightRef.current = true;
    startSlowHint(myAttempt);

    const result = await saveBeforeCloseWithTimeout(SAVE_TIMEOUT_MS);
    if (attemptRef.current !== myAttempt) return;
    closeInFlightRef.current = false;
    clearSlowHint();

    if (result.ok) {
      void closeApp().catch(() => {});
      return;
    }

    acknowledgeSaveFailure(result);
    void revealWindow().catch(() => {});
    setDialog({
      reason: "close",
      lines: result.lines,
      failedFields: result.failedFields ?? [],
      message: result.message,
      canRetry: result.canRetry,
      priorFailureKind: result.priorFailureKind ?? "line",
      saving: false,
      restoreFocusTo,
    });
  }, [clearSlowHint, settleUpdate, startSlowHint]);

  const handleBeforeUpdate = useCallback(async (): Promise<boolean> => {
    // Ignore duplicate restart clicks while already checking or showing a dialog.
    if (closeInFlightRef.current || updateInFlightRef.current || dialogRef.current !== null) {
      return false;
    }

    const restoreFocusTo = focusedElement();
    const myAttempt = ++attemptRef.current;
    updateInFlightRef.current = true;
    startSlowHint(myAttempt);

    const result = await saveBeforeCloseWithTimeout(SAVE_TIMEOUT_MS);
    if (attemptRef.current !== myAttempt) {
      updateInFlightRef.current = false;
      return false;
    }
    clearSlowHint();

    if (result.ok) {
      updateInFlightRef.current = false;
      return true;
    }

    acknowledgeSaveFailure(result);
    void revealWindow().catch(() => {});
    return new Promise<boolean>((resolve) => {
      updateResolveRef.current = resolve;
      setDialog({
        reason: "update",
        lines: result.lines,
        failedFields: result.failedFields ?? [],
        message: result.message,
        canRetry: result.canRetry,
        priorFailureKind: result.priorFailureKind ?? "line",
        saving: false,
        restoreFocusTo,
      });
    });
  }, [clearSlowHint, startSlowHint]);

  useEffect(() => {
    const unregisterUpdate = registerUpdateGuard(handleBeforeUpdate);
    let active = true;
    let unlisten: (() => void) | null = null;

    void listen("close-asked", () => {
      void handleCloseAsked();
    })
      .then((stop) => {
        if (!active) {
          stop();
          return;
        }
        unlisten = stop;
        return closeGuardReady();
      })
      .catch(() => {});

    return () => {
      active = false;
      unregisterUpdate();
      unlisten?.();
      attemptRef.current += 1;
      closeInFlightRef.current = false;
      clearSlowHint();
      settleUpdate(false);
    };
  }, [clearSlowHint, handleBeforeUpdate, handleCloseAsked, settleUpdate]);

  const onRetry = useCallback(() => {
    const current = dialogRef.current;
    if (!current || current.saving || !current.canRetry) return;
    const myAttempt = attemptRef.current;
    const reason = current.reason;
    setDialog((prev) => (prev ? { ...prev, saving: true } : null));

    void saveBeforeCloseWithTimeout(SAVE_TIMEOUT_MS).then((result) => {
      if (attemptRef.current !== myAttempt) return;
      if (result.ok) {
        setDialog(null);
        if (reason === "close") void closeApp().catch(() => {});
        else settleUpdate(true);
        return;
      }
      acknowledgeSaveFailure(result);
      setDialog((prev) =>
        prev
          ? {
              ...prev,
              lines: result.lines,
              failedFields: result.failedFields ?? [],
              message: result.message,
              canRetry: result.canRetry,
              priorFailureKind: result.priorFailureKind ?? "line",
              saving: false,
            }
          : null,
      );
    });
  }, [settleUpdate]);

  const onForce = useCallback(() => {
    const current = dialogRef.current;
    if (!current || current.saving) return;
    attemptRef.current += 1;
    closeInFlightRef.current = false;
    clearSlowHint();
    setDialog(null);
    if (current.reason === "close") void closeApp().catch(() => {});
    else settleUpdate(true);
  }, [clearSlowHint, settleUpdate]);

  const onStay = useCallback(() => {
    const current = dialogRef.current;
    if (!current || current.saving) return;
    attemptRef.current += 1;
    closeInFlightRef.current = false;
    clearSlowHint();
    setDialog(null);
    if (current.reason === "update") settleUpdate(false);
  }, [clearSlowHint, settleUpdate]);

  return {
    open: dialog !== null,
    reason: dialog?.reason ?? "close",
    lines: dialog?.lines ?? [],
    failedFields: dialog?.failedFields ?? [],
    message: dialog?.message ?? null,
    canRetry: dialog?.canRetry ?? false,
    priorFailureKind: dialog?.priorFailureKind ?? "line",
    saving: dialog?.saving ?? false,
    savingSlow,
    restoreFocusTo: dialog?.restoreFocusTo ?? null,
    onRetry,
    onForce,
    onStay,
  };
}
