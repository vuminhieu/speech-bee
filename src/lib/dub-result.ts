/** What the user can get from a video, and how long each takes. */
import type { DubbingLanguage, DubbingStep, DubLine, VideoAdds } from "@/lib/dubbing-api";

export const RESULTS: { id: VideoAdds; name: string; about: string }[] = [
  { id: "both", name: "Cả hai", about: "Giọng Việt trên lời gốc nhỏ, kèm phụ đề." },
  { id: "subtitles", name: "Vietsub", about: "Giữ nguyên tiếng gốc, thêm phụ đề Việt. Nhanh hơn vì không phải đọc." },
  { id: "voice", name: "Lồng tiếng", about: "Giọng Việt trên lời gốc nhỏ, không có phụ đề." },
];

export const hasVoice = (adds: VideoAdds) => adds !== "subtitles";
export const hasSubtitles = (adds: VideoAdds) => adds !== "voice";

/** Measured shares of the time. Keep in step with `overall` in `src-tauri/src/dubbing/library.rs`. */
const SHARES: Record<DubbingStep, number> = { listen: 0.05, translate: 0.27, read: 0.61, removeVoice: 0.03, mix: 0.02, write: 0.02 };
const DRAWING = 0.18;
/** Working time for each second of video with all steps, measured with a film of 113 minutes. */
const WORK_PER_SECOND = 0.56;

/** Of the same unit. The recogniser for Chinese is larger and has no use for the graphics card. Keep in step with `listening_weight` there. */
const LISTENING: Record<DubbingLanguage, number> = { english: SHARES.listen, chinese: 0.55, japanese: 0.06 };
const READING_SUBTITLES = 0.2;

/** Same rule as `Project::needs` in `src-tauri/src/dubbing/project.rs`. */
export function stepsFor(adds: VideoAdds): DubbingStep[] {
  return hasVoice(adds) ? ["listen", "translate", "read", "removeVoice", "mix", "write"] : ["listen", "translate", "write"];
}

/** Translation step multiplier for cards with less than 11 GiB VRAM. */
export const translateFactor = (translatesSlowly?: boolean) => (translatesSlowly ? 2 : 1);

/** Rough seconds one step takes for a video of this length. */
export function stepSeconds(videoSeconds: number, step: DubbingStep, adds: VideoAdds, burnSubtitles: boolean, language: DubbingLanguage, inVideo = false, factor = 1): number {
  const draws = hasSubtitles(adds) && burnSubtitles;
  const share = step === "write" && draws ? DRAWING : step === "listen" && inVideo ? READING_SUBTITLES : step === "listen" ? LISTENING[language] : SHARES[step];
  return videoSeconds * WORK_PER_SECOND * share * (step === "translate" ? factor : 1);
}

/** Rough seconds of work for a video of this length. */
export function workSeconds(videoSeconds: number, adds: VideoAdds, burnSubtitles: boolean, language: DubbingLanguage = "english", inVideo = false, factor = 1): { all: number; untilReview: number } {
  const time = (step: DubbingStep) => stepSeconds(videoSeconds, step, adds, burnSubtitles, language, inVideo, factor);
  return { all: stepsFor(adds).reduce((sum, step) => sum + time(step), 0), untilReview: time("listen") + time("translate") };
}

/** Rough seconds to read a whole video and mix it. */
export const voiceSeconds = (videoSeconds: number) => workSeconds(videoSeconds, "both", false).all - workSeconds(videoSeconds, "subtitles", false).all;

/** The lines that have to be read before this result can be exported, and their share of all that are read. Null when there are none. */
export function voiceLeft(project: { finished: readonly DubbingStep[]; lines: readonly Pick<DubLine, "vi" | "skip" | "spoken">[] }, adds: VideoAdds): { lines: number; share: number } | null {
  if (!hasVoice(adds) || project.finished.includes("read")) return null;
  const read = project.lines.filter((line) => line.vi && !line.skip);
  // Another voice or other words take away what was read, but not when it was heard.
  const missing = read.filter((line) => line.spoken === null).length;
  return missing === 0 ? null : { lines: missing, share: missing / read.length };
}
