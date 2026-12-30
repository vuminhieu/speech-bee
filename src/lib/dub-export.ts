/** Pure helpers for the unified Export dialog: paths, refusal states, notices, and submission guards. */
import type { Voice } from "./api.ts";
import { hasSubtitles, hasVoice, RESULTS, voiceSeconds } from "./dub-result.ts";
import { soundNotice } from "./dub-state.ts";
import type { Dubbing, DubLine, ExportChoice, ExportPlan, VideoAdds } from "./dubbing-api.ts";
import { fileName } from "./format.ts";
import { roughDuration } from "./speech-estimate.ts";

export type ExportMode = "new" | "replace";

export interface SplitPath {
  folder: string;
  stem: string;
  /** Includes the leading dot, e.g. `.mp4`. Empty if the path has no extension. */
  extension: string;
}

/** Splits a Windows or POSIX file path into its folder (without trailing separator except drive root), stem, and extension. */
export function splitFilePath(path: string): SplitPath {
  const name = fileName(path);
  const rawFolder = path.slice(0, Math.max(0, path.length - name.length));
  // Preserve `D:\` or `/` as a valid root folder; strip trailing slash elsewhere.
  const folder = /^[a-zA-Z]:[\\/]$/.test(rawFolder) || rawFolder === "/" ? rawFolder : rawFolder.replace(/[\\/]+$/, "");
  const dot = name.lastIndexOf(".");
  if (dot <= 0) return { folder, stem: name, extension: "" };
  return { folder, stem: name.slice(0, dot), extension: name.slice(dot) };
}

/** Folder display string with trailing separator kept for readability in path rows. */
export function folderOf(path: string): string {
  const name = fileName(path);
  return path.slice(0, Math.max(0, path.length - name.length));
}

/** True when the chosen result still needs reading aloud and either the main voice or any spoken line's custom voice is missing. */
export function missingVoiceForExport(
  project: { voice: string; lines: readonly Pick<DubLine, "voice" | "skip">[] },
  adds: VideoAdds,
  plan: Pick<ExportPlan, "linesToRead"> | null,
  voices: readonly Pick<Voice, "id">[],
): string | null {
  if (!hasVoice(adds) || !plan || plan.linesToRead <= 0) return null;
  const known = new Set(voices.map((v) => v.id));
  if (!known.has(project.voice)) {
    const kindName = RESULTS.find(({ id }) => id === adds)?.name ?? adds;
    return `Giọng đọc của video này không còn. Hãy mở “Tùy chọn”, chọn “${kindName}” rồi chọn giọng khác.`;
  }
  if (project.lines.some((line) => line.voice !== null && !line.skip && !known.has(line.voice))) {
    return "Có câu dùng giọng không còn nữa. Hãy chọn lại giọng cho câu đó ở bảng lời trước khi xuất.";
  }
  return null;
}

/** Guidance shown when pronunciation rules changed after lines were already read. Matches the button's own visibility rule. */
export function outdatedWordsNotice(
  project: Pick<Dubbing, "adds" | "waitsForReview" | "trimmed" | "nextStep" | "sound" | "outdatedWords">,
  adds: VideoAdds,
  fromDone: boolean,
): string | null {
  if (!hasVoice(adds)) return null;
  if (soundNotice(project)?.action !== "readAgain") return null;
  return fromDone
    ? "Cách đọc của vài từ đã đổi, giọng đã có vẫn đọc theo cách cũ. Muốn đọc lại, hãy đóng khung này, bấm “Xem và sửa lời”, rồi bấm “Đọc lại câu bị đổi” ở phía trên video."
    : "Cách đọc của vài từ đã đổi, giọng đã có vẫn đọc theo cách cũ. Muốn đọc lại, hãy đóng khung này rồi bấm “Đọc lại câu bị đổi” ở phía trên video.";
}

/** Summary of what the export will do (reading changed lines, mixing, encoding). */
export function exportWorkNotice(
  plan: Pick<ExportPlan, "linesToRead" | "linesReadAloud">,
  adds: VideoAdds,
  burnSubtitles: boolean,
  videoSeconds: number,
): string {
  if (hasVoice(adds) && plan.linesToRead > 0) {
    const share = plan.linesReadAloud > 0 ? plan.linesToRead / plan.linesReadAloud : 1;
    const time = roughDuration(share * voiceSeconds(videoSeconds));
    if (plan.linesToRead >= plan.linesReadAloud && plan.linesReadAloud > 0) {
      return `Sẽ đọc mọi câu (mất ${time}), rồi ghi video. Không dịch lại câu nào.`;
    }
    return `Sẽ đọc lại ${plan.linesToRead.toLocaleString("vi-VN")} câu đã sửa (mất ${time}), rồi ghi video. Không dịch lại câu nào.`;
  }
  if (!hasVoice(adds)) {
    const draws = hasSubtitles(adds) && burnSubtitles;
    return `Ghi phụ đề mới vào video${draws ? ", hình phải nén lại nên lâu hơn" : ""}. Không dịch lại câu nào.`;
  }
  return "Các câu đều đã có giọng, chỉ cần ghép tiếng và ghi video.";
}

/** Notice shown when a custom name collides with an existing file in the chosen folder. */
export function nameTakenNotice(newPlace: string): string {
  return `Tên này đã có trong thư mục — sẽ lưu thành “${fileName(newPlace)}” để không ghi đè tệp sẵn có.`;
}

/** Whether the user can start exporting with the current plan and selections. */
export function canSubmitExport(input: {
  plan: ExportPlan | null;
  planError?: string | null;
  mode: ExportMode;
  loading: boolean;
  submitting: boolean;
  missingVoice: string | null;
}): boolean {
  const { plan, planError = null, mode, loading, submitting, missingVoice } = input;
  if (loading || submitting || !plan || planError !== null || missingVoice !== null) return false;
  if (plan.refusal !== null) return false;
  if (mode === "replace") {
    return plan.replace !== null && plan.replace.seen !== null && plan.replace.refusal === null;
  }
  return true;
}

export interface SubmitVerificationResult {
  proceed: boolean;
  plan: ExportPlan;
  nextMode: ExportMode;
  submitRefusal: string | null;
}

/**
 * Applies the fresh `export_plan` response checked right when the user clicks "Xuất video".
 * Transient/submit-time refusals (e.g. file in use, low disk space) are surfaced in `submitRefusal`
 * instead of locking `plan.refusal`, so the user can retry immediately or switch to saving a new file.
 */
export function applySubmitVerification(verified: ExportPlan, choice: ExportChoice): SubmitVerificationResult {
  const currentMode: ExportMode = choice.place.kind;
  const replaceUnavailable = verified.replace === null || verified.replace.seen === null || verified.replace.refusal !== null;
  if (verified.refusal !== null) {
    const isFieldRefusal = verified.refusal.code === "badName" || verified.refusal.code === "folderGone";
    const nextMode: ExportMode = currentMode === "replace" && replaceUnavailable ? "new" : currentMode;
    return {
      proceed: false,
      plan: isFieldRefusal ? verified : { ...verified, refusal: null },
      nextMode,
      submitRefusal: isFieldRefusal ? null : verified.refusal.message,
    };
  }
  if (currentMode === "replace" && replaceUnavailable) {
    return {
      proceed: false,
      plan: verified,
      nextMode: "new",
      submitRefusal: verified.replace?.refusal?.message ?? "Không ghi đè được bản cũ. Hãy lưu thành tệp mới.",
    };
  }
  return { proceed: true, plan: verified, nextMode: currentMode, submitRefusal: null };
}

/** Builds the `ExportChoice` payload sent to `export_dubbing`, or null if incomplete. */
export function buildExportChoice(input: {
  adds: VideoAdds;
  burnSubtitles: boolean;
  mode: ExportMode;
  editingPlace: boolean;
  folder: string;
  stem: string;
  plan: ExportPlan | null;
}): ExportChoice | null {
  const { adds, burnSubtitles, mode, editingPlace, folder, stem, plan } = input;
  if (mode === "replace") {
    if (!plan?.replace || !plan.replace.seen || plan.replace.refusal !== null) return null;
    return { adds, burnSubtitles, place: { kind: "replace", path: plan.replace.path, seen: plan.replace.seen } };
  }
  return {
    adds,
    burnSubtitles,
    place: { kind: "new", at: editingPlace ? { folder, stem } : null },
  };
}

/** Toast message when the user stopped an export before the file was placed on disk. */
export function stoppedBeforeSaveNotice(hadOldVideo: boolean): string {
  return hadOldVideo ? "Đã dừng. Bản cũ vẫn còn nguyên." : "Đã dừng.";
}

/** Toast message when the user clicked Stop after the new file was already placed on disk. */
export function stoppedAfterSaveNotice(exported: { replaced: boolean; afterStop: boolean }): string | null {
  if (!exported.afterStop) return null;
  return exported.replaced
    ? "Video mới đã được lưu trước khi kịp dừng và đã thay bản cũ."
    : "Video mới đã được lưu trước khi kịp dừng.";
}

export interface ExportStopNotice {
  message: string;
  /** True when stopped before placement, so no new video was written. */
  stoppedBeforeSave: boolean;
}

/** Picks the stop toast notice for an `export_dubbing` response (pre-save vs post-save stop). */
export function exportStopNotice(res: {
  stopped?: boolean;
  oldIntact?: boolean;
  replaced: boolean;
  afterStop: boolean;
}): ExportStopNotice | null {
  if (res.stopped) {
    return {
      message: stoppedBeforeSaveNotice(res.oldIntact === true),
      stoppedBeforeSave: true,
    };
  }
  const after = stoppedAfterSaveNotice(res);
  if (after) {
    return {
      message: after,
      stoppedBeforeSave: false,
    };
  }
  return null;
}

export interface OptionsFooter {
  secondaryLabel: string | null;
  primaryLabel: string | null;
  /** True when clicking the primary button only saves settings without running a redo job. */
  primarySavesOnly: boolean;
  outputNote: string | null;
}

/** Labels and output safety note for the `DubOptions` footer (re-translating or re-running always writes a new file). */
export function optionsFooterState(input: {
  changed: boolean;
  onlySaves: boolean;
  redoFrom: "video" | "translation" | "words";
  stops: boolean;
  hadVideo: boolean;
  upToDate: boolean;
}): OptionsFooter {
  const { changed, onlySaves, redoFrom, stops, hadVideo, upToDate } = input;
  if (onlySaves) {
    return {
      secondaryLabel: null,
      primaryLabel: "Lưu tùy chọn",
      primarySavesOnly: true,
      outputNote: hadVideo && changed ? "Tùy chọn sẽ được lưu. Sau khi duyệt, bấm “Xuất video” để xuất bản mới hoặc ghi đè." : null,
    };
  }
  if (!changed && redoFrom === "video" && upToDate) {
    return { secondaryLabel: "Đóng", primaryLabel: null, primarySavesOnly: false, outputNote: null };
  }
  const secondaryLabel = changed ? "Chỉ lưu" : "Đóng";
  if (redoFrom === "words" && stops) {
    return {
      secondaryLabel,
      primaryLabel: "Lấy lời để duyệt",
      primarySavesOnly: false,
      outputNote: hadVideo ? "Dịch lại sẽ ra tệp mới sau khi duyệt; bản video cũ được giữ nguyên." : null,
    };
  }
  if (redoFrom === "translation" && stops) {
    return {
      secondaryLabel,
      primaryLabel: "Dịch lại để duyệt",
      primarySavesOnly: false,
      outputNote: hadVideo ? "Dịch lại sẽ ra tệp mới sau khi duyệt; bản video cũ được giữ nguyên." : null,
    };
  }
  if (redoFrom === "words" || redoFrom === "translation") {
    return {
      secondaryLabel,
      primaryLabel: redoFrom === "words" ? "Lấy lời và tạo tệp mới" : "Dịch lại và tạo tệp mới",
      primarySavesOnly: false,
      outputNote: "Dịch lại luôn lưu thành tệp mới, không ghi đè bản cũ.",
    };
  }
  if (hadVideo) {
    return {
      secondaryLabel,
      primaryLabel: "Tạo tệp mới",
      primarySavesOnly: false,
      outputNote: "Luôn lưu thành tệp mới, không ghi đè bản cũ. Muốn ghi đè, hãy dùng nút “Xuất video”.",
    };
  }
  return { secondaryLabel, primaryLabel: "Tạo video", primarySavesOnly: false, outputNote: null };
}
