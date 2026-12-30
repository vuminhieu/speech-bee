/** What has to be done to make a video again with other options, and how long that takes. */
import { stepSeconds, stepsFor } from "./dub-result.ts";
import type { Dubbing, DubbingLanguage, DubbingSettings, DubbingStep, DubLine, SubtitleSource } from "./dubbing-api.ts";

/** What is made anew, besides the video itself. The same as `Redo` in `src-tauri/src/dubbing/redo.rs`. */
export type Redo = { from: "video" } | { from: "translation" } | { from: "words"; language: DubbingLanguage; subtitles: SubtitleSource | null };

type Before = Pick<Dubbing, "language" | "voice" | "originalVoice" | "finished" | "trimmed" | "source"> & { lines: readonly Pick<DubLine, "en" | "vi" | "skip" | "edited" | "spoken" | "voice">[] };
type Settings = Pick<DubbingSettings, "adds" | "burnSubtitles" | "voice" | "originalVoice">;

/** Would be translated again. Same rule as `Line::forget_translation` in `src-tauri/src/dubbing/project.rs`. */
const isTranslatedAgain = (line: Before["lines"][number]) => line.en !== "" && !line.edited && (!line.skip || line.vi === "");
export const canTranslateAgain = (project: Pick<Before, "lines">) => project.lines.some(isTranslatedAgain);

/** Rows without a name are not used. */
const told = (names: DubbingSettings["names"]) => names.map(({ name, heard }) => [name.trim(), heard.trim()]).filter(([name]) => name !== "");

/** These only matter to the translator, so without a new translation they change nothing. */
export const asksForTranslation = (before: Pick<DubbingSettings, "kind" | "notes" | "names">, now: Pick<DubbingSettings, "kind" | "notes" | "names">) =>
  before.kind !== now.kind || before.notes.trim() !== now.notes.trim() || JSON.stringify(told(before.names)) !== JSON.stringify(told(now.names));

/** The same settings, whatever else the objects hold. */
export const isSame = (a: DubbingSettings, b: DubbingSettings) =>
  a.kind === b.kind && a.notes === b.notes && JSON.stringify(a.names) === JSON.stringify(b.names) && a.voice === b.voice && a.originalVoice === b.originalVoice && a.adds === b.adds && a.burnSubtitles === b.burnSubtitles && JSON.stringify(a.look) === JSON.stringify(b.look);

/** `lines` is null when all of them are done. */
export interface RedoStep {
  step: DubbingStep;
  lines: number | null;
}

export function redoWork(project: Before, settings: Settings, redo: Redo, stopForReview: boolean, translateFactor = 1): { steps: RedoStep[]; seconds: number } {
  const { finished, lines, trimmed } = project;
  const fromWords = redo.from === "words";
  const translated = lines.filter(isTranslatedAgain);
  const spoken = lines.filter((line) => (line.vi !== "" && !line.skip) || (redo.from === "translation" && isTranslatedAgain(line)));
  const isSilent = (line: (typeof lines)[number]) =>
    line.spoken === null || (redo.from === "translation" && isTranslatedAgain(line)) || (line.voice === null && settings.voice !== project.voice);
  const read = spoken.filter(isSilent);
  const reads = fromWords || read.length > 0;
  /** Finished part of all lines, or null for a step that is not needed. */
  const share = (step: DubbingStep): number | null => {
    switch (step) {
      case "listen":
        return fromWords && (!redo.subtitles || redo.subtitles.inVideo) ? 1 : null;
      case "translate":
        if (fromWords) return redo.subtitles?.vietnamese ? null : 1;
        return redo.from === "translation" && translated.length > 0 ? translated.length / lines.length : null;
      case "read":
        return fromWords ? 1 : reads ? read.length / spoken.length : null;
      case "removeVoice":
        return fromWords || trimmed || !finished.includes(step) ? 1 : null;
      case "mix":
        return reads || trimmed || settings.originalVoice !== project.originalVoice || !finished.includes(step) ? 1 : null;
      case "write":
        return 1;
    }
  };
  const stops = stopForReview && redo.from !== "video";
  const language = fromWords ? redo.language : project.language;
  const wanted = stepsFor(settings.adds).filter((step) => !stops || step === "listen" || step === "translate");
  const steps: RedoStep[] = [];
  let seconds = 0;
  for (const step of wanted) {
    const part = share(step);
    if (part === null) continue;
    seconds += part * stepSeconds(project.source?.seconds ?? 0, step, settings.adds, settings.burnSubtitles, language, fromWords && redo.subtitles?.inVideo, translateFactor);
    const count = step === "translate" ? translated.length : read.length;
    steps.push({ step, lines: part < 1 && (step === "translate" || step === "read") ? count : null });
  }
  return { steps, seconds };
}

/** "Dịch lại 12 câu → Đọc lại mọi câu → Ghi video". */
export function describeWork(steps: readonly RedoStep[], stopsForReview: boolean, inVideo = false): string {
  const lines = (count: number | null) => (count === null ? "mọi câu" : `${count.toLocaleString("vi-VN")} câu`);
  const names: Record<DubbingStep, (count: number | null) => string | null> = {
    listen: () => (inVideo ? "Lấy phụ đề trong video" : "Nghe lại"),
    translate: (count) => `Dịch ${lines(count)}`,
    read: (count) => `Đọc ${lines(count)}`,
    // Too short to be worth a word of its own.
    removeVoice: () => null,
    mix: () => "Ghép tiếng",
    write: () => "Ghi video",
  };
  return [...steps.map(({ step, lines }) => names[step](lines)), stopsForReview ? "Dừng cho bạn duyệt" : null].filter(Boolean).join(" → ");
}

/** Nothing would come out differently than in the video that is there. */
export const isUpToDate = (project: Pick<Dubbing, "exported" | "lastVideo"> & DubbingSettings, settings: DubbingSettings, redo: Redo) =>
  project.exported && project.lastVideo !== null && redo.from === "video" && settings.voice === project.voice && settings.originalVoice === project.originalVoice && isSameResult(project, settings);

/** What cannot be seen in the video does not count. */
function isSameResult(before: DubbingSettings, now: DubbingSettings): boolean {
  const draws = (settings: DubbingSettings) => settings.adds !== "voice" && settings.burnSubtitles;
  return before.adds === now.adds && draws(before) === draws(now) && (!draws(now) || JSON.stringify(before.look) === JSON.stringify(now.look));
}

