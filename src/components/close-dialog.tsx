/**
 * Alert dialog shown when unsaved edits fail to save while closing or updating the app,
 * plus a subtle "Đang lưu…" indicator when a close/update save takes longer than half a second.
 */
import { SpinnerIcon, WarningCircleIcon } from "@phosphor-icons/react";
import { useEffect, useRef } from "react";
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { type CloseReason, useCloseGuard } from "@/hooks/use-close-guard";
import { describeCloseFailure, type FailedChangeKind, type FailedLineField, type LineTextField } from "@/lib/unsaved-text";

export type { CloseReason };

export interface CloseDialogProps {
  open: boolean;
  /** Whether triggered by closing the window or restarting for an app update. */
  reason?: CloseReason;
  /** 1-based line numbers that failed to save. Empty when the failed edit's field is already gone or unknown. */
  lines: number[];
  /** Exact line+field pairs that failed, so focus returns to the failing field (e.g. Vietnamese vs original). */
  failedFields?: FailedLineField[];
  /** System error detail from the failed save, if available. */
  message: string | null;
  /** True when pending edits can still be retried. False hides "Thử lại" and shows "Ở lại". */
  canRetry: boolean;
  /** Whether an unrecovered prior failure was a line edit or another project change (options, voice, etc.). */
  priorFailureKind?: FailedChangeKind;
  /** True while a retry save is running. */
  saving?: boolean;
  /** True while an initial close/update save has been waiting for over 500ms. */
  savingSlow?: boolean;
  /** Element focused before the dialog opened, restored when the user stays (e.g. via Esc). */
  restoreFocusTo?: HTMLElement | null;
  /** Retries saving the unsaved edits. */
  onRetry: () => void;
  /** Proceeds to close (or update) despite unsaved edits. */
  onForce: () => void;
  /** Closes the dialog and stays in the app to continue editing. */
  onStay: () => void;
}

function isVisibleControl(el: HTMLElement | null): el is HTMLElement {
  return el !== null && el.isConnected && (typeof el.checkVisibility !== "function" || el.checkVisibility());
}

/** Presentational alert dialog when saving unsaved text fails on app close or app update. */
export function CloseDialogView({
  open,
  reason = "close",
  lines,
  failedFields = [],
  message,
  canRetry,
  priorFailureKind = "line",
  saving = false,
  savingSlow = false,
  restoreFocusTo = null,
  onRetry,
  onForce,
  onStay,
}: CloseDialogProps) {
  const contentRef = useRef<HTMLDivElement>(null);
  const primaryButton = useRef<HTMLButtonElement>(null);
  /** Kept across the open -> closed transition so `onCloseAutoFocus` can restore focus cleanly. */
  const restoreTarget = useRef<HTMLElement | null>(null);
  const failedTarget = useRef<{ line: number; field?: LineTextField } | null>(null);
  if (open) {
    if (restoreFocusTo) restoreTarget.current = restoreFocusTo;
    if (lines[0] !== undefined) {
      const match = failedFields.find((item) => item.line === lines[0]);
      failedTarget.current = { line: lines[0], field: match?.field };
    } else {
      failedTarget.current = null;
    }
  }

  // Re-focus the primary button when a retry attempt finishes and still fails (disabling it during save blurred it).
  const wasSaving = useRef(false);
  useEffect(() => {
    if (open && wasSaving.current && !saving) {
      primaryButton.current?.focus();
    }
    wasSaving.current = saving;
  }, [open, saving]);

  const title = canRetry ? "Không lưu được câu bạn đang sửa" : "Có câu sửa trước đó chưa lưu được";
  const forceLabel = reason === "update" ? "Vẫn cập nhật" : "Vẫn đóng";
  const description = describeCloseFailure(reason, lines, canRetry, priorFailureKind);

  return (
    <>
      {!open && savingSlow && (
        <div
          role="status"
          aria-live="polite"
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/25 backdrop-blur-[1px]"
        >
          <div className="bg-popover text-popover-foreground studio-elevated flex items-center gap-2.5 rounded-xl border px-4 py-3 text-sm font-medium">
            <SpinnerIcon className="size-4 animate-spin" />
            <span>Đang lưu…</span>
          </div>
        </div>
      )}
      <AlertDialog open={open} onOpenChange={(next) => !next && !saving && onStay()}>
        <AlertDialogContent
          ref={contentRef}
          onOpenAutoFocus={(event) => {
            event.preventDefault();
            primaryButton.current?.focus();
          }}
          onCloseAutoFocus={(event) => {
            const target = restoreTarget.current;
            const failed = failedTarget.current;
            restoreTarget.current = null;
            failedTarget.current = null;

            // If another modal dialog (e.g. DubOptions, DubExport) is open underneath, keep focus inside it.
            const otherDialog = Array.from(
              document.querySelectorAll<HTMLElement>(
                '[role="dialog"][data-state="open"], [role="alertdialog"][data-state="open"]',
              ),
            ).find((el) => el !== contentRef.current && isVisibleControl(el));
            if (otherDialog) {
              event.preventDefault();
              if (isVisibleControl(target) && otherDialog.contains(target)) {
                target.focus();
              } else {
                otherDialog.focus();
              }
              return;
            }

            const isField = isVisibleControl(target) && (target.tagName === "TEXTAREA" || target.tagName === "INPUT");
            if (isField) {
              event.preventDefault();
              target.focus();
              return;
            }
            if (failed !== null) {
              const rowSelector = `#dub-line-${failed.line - 1}`;
              const rowField =
                (failed.field
                  ? document.querySelector<HTMLTextAreaElement>(`${rowSelector} textarea[data-line-field="${failed.field}"]`)
                  : null) ?? document.querySelector<HTMLTextAreaElement>(`${rowSelector} textarea`);
              if (isVisibleControl(rowField)) {
                event.preventDefault();
                rowField.scrollIntoView({ block: "nearest" });
                rowField.focus();
                return;
              }
            }
            if (isVisibleControl(target)) {
              event.preventDefault();
              target.focus();
            }
          }}
          onEscapeKeyDown={(event) => {
            if (saving) event.preventDefault();
          }}
        >
          <AlertDialogHeader>
            <AlertDialogTitle>{title}</AlertDialogTitle>
            <AlertDialogDescription>{description}</AlertDialogDescription>
          </AlertDialogHeader>

          {message && (
            <div role="alert" className="border-destructive/40 flex items-start gap-2.5 rounded-lg border px-3 py-2 text-sm">
              <WarningCircleIcon className="text-destructive mt-0.5 size-5 shrink-0" />
              <p className="selectable text-destructive min-w-0 break-words">{message}</p>
            </div>
          )}

          <AlertDialogFooter>
            <Button
              type="button"
              variant="destructive"
              disabled={saving}
              onClick={() => {
                restoreTarget.current = null;
                failedTarget.current = null;
                onForce();
              }}
            >
              {forceLabel}
            </Button>
            {canRetry ? (
              <Button ref={primaryButton} type="button" variant="default" disabled={saving} onClick={onRetry}>
                {saving ? (
                  <>
                    <SpinnerIcon className="animate-spin" /> Đang lưu…
                  </>
                ) : (
                  "Thử lại"
                )}
              </Button>
            ) : (
              <Button ref={primaryButton} type="button" variant="default" disabled={saving} onClick={onStay}>
                Ở lại
              </Button>
            )}
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  );
}

/** Mounted once inside `App`; intercepts close and update restarts to save unsaved line edits first. */
export function CloseDialog() {
  const guard = useCloseGuard();
  return <CloseDialogView {...guard} />;
}
