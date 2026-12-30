import { ArrowsClockwiseIcon, ExportIcon, FilePlusIcon, SpinnerIcon, WarningCircleIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useEffect, useId, useRef, useState } from "react";
import { DubExportPlace } from "@/components/dub-export-place";
import { DubResult } from "@/components/dub-result";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import type { Voice } from "@/lib/api";
import {
  applySubmitVerification,
  buildExportChoice,
  canSubmitExport,
  type ExportMode,
  exportWorkNotice,
  folderOf,
  missingVoiceForExport,
  outdatedWordsNotice,
  splitFilePath,
} from "@/lib/dub-export";
import {
  type Dubbing,
  type ExportChoice,
  type ExportPlan,
  exportPlan,
  type VideoAdds,
} from "@/lib/dubbing-api";
import { errorMessage, fileName } from "@/lib/format";

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  project: Dubbing;
  voices: Voice[];
  /** True when opened from `DubDone` ("Lưu bản khác…"), which uses a distinct B3 instruction. */
  fromDone?: boolean;
  /** Optional starting video type (e.g., resuming an interrupted export). Always defaults to "new file". */
  initialAdds?: VideoAdds;
  initialBurnSubtitles?: boolean;
  onExport: (choice: ExportChoice) => void;
}

/** Unified Export dialog: choose result type, save as a new file (default) or safely overwrite the last export. Mount with a fresh `key` each time it opens. */
export function DubExport({
  open,
  onOpenChange,
  project,
  voices,
  fromDone = false,
  initialAdds,
  initialBurnSubtitles,
  onExport,
}: Props) {
  const modeGroup = useId();
  const replaceReasonId = useId();
  const [result, setResult] = useState({
    adds: initialAdds ?? project.adds,
    burnSubtitles: initialBurnSubtitles ?? project.burnSubtitles,
  });
  const [mode, setMode] = useState<ExportMode>("new");
  const [placeExpanded, setPlaceExpanded] = useState(false);
  /** Non-null only once the user explicitly picked a folder or edited the filename stem. */
  const [customFolder, setCustomFolder] = useState<string | null>(null);
  const [customStem, setCustomStem] = useState<string | null>(null);
  const [defaultStem, setDefaultStem] = useState("");
  const [extension, setExtension] = useState("");
  const [plan, setPlan] = useState<ExportPlan | null>(null);
  const [loading, setLoading] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [planError, setPlanError] = useState<string | null>(null);
  const [submitRefusal, setSubmitRefusal] = useState<string | null>(null);
  const [retryTick, setRetryTick] = useState(0);
  const requestId = useRef(0);
  const mountedRef = useRef(true);
  const defaultFolderRef = useRef("");
  const changePlaceButtonRef = useRef<HTMLButtonElement>(null);
  const focusedBeforeSubmit = useRef<HTMLElement | null>(null);

  const hasCustomPlace = customFolder !== null || customStem !== null;
  /** Only send custom destination edits to `export_plan` while saving as a new file. */
  const useCustomPlace = mode === "new" && hasCustomPlace;
  const planParts = plan ? splitFilePath(plan.newPlace) : { folder: "", stem: "", extension: "" };
  const shownFolder = customFolder ?? (planParts.folder || defaultFolderRef.current);
  const shownStem = customStem ?? (defaultStem || planParts.stem);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      requestId.current++;
    };
  }, []);

  const handleOpenChange = (nextOpen: boolean) => {
    if (!nextOpen) {
      // Invalidate any in-flight plan check or submit verification so closing never triggers an export.
      requestId.current++;
      setSubmitting(false);
    }
    onOpenChange(nextOpen);
  };

  // Fetch read-only export plan whenever the dialog opens, mode/result changes, or custom destination edits settle.
  useEffect(() => {
    if (!open) return;
    const currentRequest = ++requestId.current;
    setLoading(true);
    setPlanError(null);
    setSubmitRefusal(null);

    const delay = useCustomPlace && placeExpanded && customStem !== null ? 140 : 0;
    const timer = window.setTimeout(() => {
      void (async () => {
        try {
          let next: ExportPlan;
          if (!useCustomPlace) {
            // In replace mode (or default new place), ignore custom new-file edits so they cannot block overwriting.
            next = await exportPlan(project.id, result.adds, result.burnSubtitles, null);
            if (currentRequest !== requestId.current) return;
            const baseParts = splitFilePath(next.newPlace);
            if (baseParts.folder) defaultFolderRef.current = baseParts.folder;
            setDefaultStem(baseParts.stem);
          } else if (customStem === null && customFolder !== null) {
            // Folder was changed without editing the filename stem: keep the default stem for the current video kind.
            const base = await exportPlan(project.id, result.adds, result.burnSubtitles, null);
            if (currentRequest !== requestId.current) return;
            const baseParts = splitFilePath(base.newPlace);
            if (baseParts.folder) defaultFolderRef.current = baseParts.folder;
            setDefaultStem(baseParts.stem);
            next = await exportPlan(project.id, result.adds, result.burnSubtitles, {
              kind: "new",
              at: { folder: customFolder, stem: baseParts.stem },
            });
          } else {
            const folder = customFolder ?? defaultFolderRef.current;
            next = await exportPlan(project.id, result.adds, result.burnSubtitles, {
              kind: "new",
              at: { folder, stem: customStem ?? "" },
            });
          }
          if (currentRequest !== requestId.current) return;
          setPlan(next);
          setLoading(false);
          const parts = splitFilePath(next.newPlace);
          if (customFolder === null && parts.folder) defaultFolderRef.current = parts.folder;
          if (parts.extension) setExtension(parts.extension);
          if (next.replace === null || next.replace.seen === null || next.replace.refusal !== null) {
            setMode((prev) => (prev === "replace" ? "new" : prev));
          }
        } catch (e) {
          if (currentRequest !== requestId.current) return;
          setPlanError(errorMessage(e));
          setLoading(false);
        }
      })();
    }, delay);

    return () => window.clearTimeout(timer);
  }, [open, project.id, result.adds, result.burnSubtitles, useCustomPlace, placeExpanded, customFolder, customStem, retryTick]);

  const missingVoice = missingVoiceForExport(project, result.adds, plan, voices);
  const outdated = outdatedWordsNotice(project, result.adds, fromDone);
  const canSubmit = canSubmitExport({ plan, planError, mode, loading, submitting, missingVoice });

  const startEditingPlace = () => {
    if (plan) {
      const parts = splitFilePath(plan.newPlace);
      if (parts.folder && !defaultFolderRef.current) defaultFolderRef.current = parts.folder;
      if (parts.extension) setExtension(parts.extension);
    }
    setMode("new");
    setPlaceExpanded(true);
  };

  const focusChangePlace = () => {
    requestAnimationFrame(() => changePlaceButtonRef.current?.focus());
  };

  const resetPlace = () => {
    setPlaceExpanded(false);
    setCustomFolder(null);
    setCustomStem(null);
    setSubmitRefusal(null);
    focusChangePlace();
  };

  const collapsePlace = () => {
    setPlaceExpanded(false);
    focusChangePlace();
  };

  const submit = async () => {
    const choice = buildExportChoice({
      adds: result.adds,
      burnSubtitles: result.burnSubtitles,
      mode,
      editingPlace: hasCustomPlace,
      folder: shownFolder,
      stem: shownStem,
      plan,
    });
    if (!choice || submitting) return;
    focusedBeforeSubmit.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    let shouldRestoreFocus = false;
    setSubmitting(true);
    setSubmitRefusal(null);
    const currentRequest = ++requestId.current;
    try {
      const verified = await exportPlan(project.id, choice.adds, choice.burnSubtitles, choice.place);
      if (currentRequest !== requestId.current) return;
      const checked = applySubmitVerification(verified, choice);
      setPlan(checked.plan);
      setMode(checked.nextMode);
      if (!checked.proceed) {
        setSubmitRefusal(checked.submitRefusal);
        shouldRestoreFocus = true;
        return;
      }
      handleOpenChange(false);
      onExport(choice);
    } catch (e) {
      if (currentRequest !== requestId.current) return;
      setSubmitRefusal(errorMessage(e));
      shouldRestoreFocus = true;
    } finally {
      if (mountedRef.current) {
        setSubmitting(false);
        if (shouldRestoreFocus) {
          const target = focusedBeforeSubmit.current;
          requestAnimationFrame(() => {
            if (target?.isConnected) target.focus();
          });
        }
      }
    }
  };

  const hiddenFieldRefusal =
    !placeExpanded && plan?.refusal && (plan.refusal.code === "badName" || plan.refusal.code === "folderGone")
      ? plan.refusal.message
      : null;

  const inlineAlert =
    submitRefusal ??
    planError ??
    hiddenFieldRefusal ??
    (plan?.refusal && plan.refusal.code !== "badName" && plan.refusal.code !== "folderGone" ? plan.refusal.message : null);

  const canRetry = planError !== null || plan?.refusal?.code === "noSpace" || submitRefusal !== null;
  const replacePlan = plan?.replace ?? null;
  const replaceLocked = replacePlan !== null && (replacePlan.refusal !== null || replacePlan.seen === null);

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent title="Xuất video" className="max-w-lg" bodyClassName="flex flex-1 flex-col overflow-hidden p-0">
        <DialogDescription className="sr-only">Chọn kiểu video và cách lưu thành tệp mới hoặc ghi đè bản cũ</DialogDescription>

        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
          <fieldset disabled={submitting} className="grid min-w-0 grid-cols-1 gap-4">
            <DubResult
              value={result}
              onChange={(part) => {
                setResult((previous) => ({ ...previous, ...part }));
                setSubmitRefusal(null);
              }}
            />

            <fieldset className="grid min-w-0 grid-cols-1 gap-2.5">
              <legend className="mb-1 text-sm font-medium">Cách lưu</legend>

              {/* Card 1: Save as a new file (always default, never overwrites existing files). */}
              <div
                className={cn(
                  "min-w-0 rounded-xl border p-3 transition-colors duration-150",
                  mode === "new" ? "border-ring bg-accent/25" : "bg-surface-elevated/60",
                )}
              >
                <div className="flex min-w-0 flex-wrap items-start justify-between gap-2">
                  <label className="flex min-w-0 flex-1 cursor-pointer items-start gap-2.5">
                    <input
                      type="radio"
                      name={modeGroup}
                      className="accent-primary mt-1 shrink-0"
                      checked={mode === "new"}
                      onChange={() => {
                        setMode("new");
                        setSubmitRefusal(null);
                      }}
                    />
                    <span className="min-w-0 flex-1">
                      <span className="flex items-center gap-1.5 font-medium">
                        <FilePlusIcon className="size-4 shrink-0" aria-hidden />
                        Lưu thành tệp mới
                      </span>
                      {!placeExpanded && plan && (
                        <span className="mt-1 block min-w-0 text-xs">
                          <span className="text-foreground block truncate font-medium" title={plan.newPlace}>
                            {fileName(plan.newPlace)}
                          </span>
                          <span className="text-muted-foreground block truncate" title={folderOf(plan.newPlace)}>
                            {folderOf(plan.newPlace)}
                          </span>
                        </span>
                      )}
                      {!placeExpanded && !plan && loading && (
                        <span className="text-muted-foreground mt-1 block text-xs">Đang kiểm tra nơi lưu…</span>
                      )}
                    </span>
                  </label>
                  {!placeExpanded && (
                    <Button
                      ref={changePlaceButtonRef}
                      type="button"
                      variant="outline"
                      size="sm"
                      disabled={!plan}
                      onClick={startEditingPlace}
                    >
                      Đổi chỗ lưu…
                    </Button>
                  )}
                </div>

                {placeExpanded && (
                  <DubExportPlace
                    stem={shownStem}
                    extension={extension}
                    folder={shownFolder}
                    newPlace={plan?.newPlace ?? null}
                    nameTaken={plan?.nameTaken ?? false}
                    refusal={plan?.refusal ?? null}
                    onStemChange={(stem) => {
                      setCustomStem(stem);
                      setSubmitRefusal(null);
                    }}
                    onFolderChange={(folder) => {
                      setCustomFolder(folder);
                      setSubmitRefusal(null);
                      // Re-check even when re-selecting the same folder (e.g., after reconnecting a drive).
                      setRetryTick((n) => n + 1);
                    }}
                    onReset={resetPlace}
                    onCollapse={collapsePlace}
                    onEnter={() => {
                      if (canSubmit) void submit();
                    }}
                  />
                )}
              </div>

              {/* Card 2: Overwrite previous export (hidden when project has never produced a video). */}
              {replacePlan && (
                <label
                  className={cn(
                    "flex min-w-0 items-start gap-2.5 rounded-xl border p-3 transition-colors duration-150",
                    replaceLocked
                      ? "bg-muted/40 cursor-not-allowed opacity-65"
                      : mode === "replace"
                        ? "border-ring bg-accent/25 cursor-pointer"
                        : "bg-surface-elevated/60 hover:border-ring/40 cursor-pointer",
                  )}
                >
                  <input
                    type="radio"
                    name={modeGroup}
                    className="accent-primary mt-1 shrink-0"
                    checked={mode === "replace"}
                    disabled={replaceLocked}
                    aria-disabled={replaceLocked || undefined}
                    aria-describedby={replaceReasonId}
                    onChange={() => {
                      setMode("replace");
                      setPlaceExpanded(false);
                      setSubmitRefusal(null);
                    }}
                  />
                  <span className="min-w-0 flex-1">
                    <span className="flex items-center gap-1.5 font-medium">
                      <ArrowsClockwiseIcon className="size-4 shrink-0" aria-hidden />
                      Ghi đè bản cũ
                    </span>
                    <span className="text-muted-foreground mt-0.5 block text-xs [overflow-wrap:anywhere]">
                      {replaceLocked
                        ? `Thay ${fileName(replacePlan.path)}`
                        : `Thay ${fileName(replacePlan.path)} trong ${folderOf(replacePlan.path)}`}
                    </span>
                    {replaceLocked ? (
                      <span id={replaceReasonId} className="text-muted-foreground mt-1 block text-xs">
                        {replacePlan.refusal?.message}
                      </span>
                    ) : (
                      <span id={replaceReasonId} className="text-warning mt-1 flex items-center gap-1 text-xs font-medium">
                        <WarningCircleIcon weight="fill" className="size-3.5 shrink-0" aria-hidden />
                        Không lấy lại được bản trước.
                      </span>
                    )}
                  </span>
                </label>
              )}
            </fieldset>

            {inlineAlert && (
              <TaskError
                message={inlineAlert}
                onRetry={
                  canRetry
                    ? () => {
                        setSubmitRefusal(null);
                        setRetryTick((n) => n + 1);
                      }
                    : undefined
                }
              />
            )}

            {(missingVoice || plan) && (
              <p className="bg-accent/50 rounded-lg px-3 py-2.5 text-sm" role="status">
                {missingVoice ?? exportWorkNotice(plan!, result.adds, result.burnSubtitles, project.source?.seconds ?? 0)}
              </p>
            )}

            {outdated && (
              <p className="bg-accent/50 rounded-lg px-3 py-2.5 text-sm" role="status">
                {outdated}
              </p>
            )}
          </fieldset>
        </div>

        <div className="flex shrink-0 flex-wrap items-center justify-end gap-2 border-t px-5 py-3.5">
          <Button type="button" variant="outline" size="lg" onClick={() => handleOpenChange(false)}>
            Hủy
          </Button>
          <Button type="button" size="lg" disabled={!canSubmit} onClick={() => void submit()}>
            {submitting || loading ? <SpinnerIcon className="animate-spin" /> : <ExportIcon weight="fill" />}
            Xuất video
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
