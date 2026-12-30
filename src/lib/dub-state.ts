import { watchText } from "./dub-check.ts";
import type { Dubbing, DubbingSummary, ReadAhead } from "./dubbing-api.ts";

/** What the list says about a dubbing. */
export function stateOf(item: Pick<DubbingSummary, "problem" | "exported" | "placesToWatch" | "trimmed" | "nextStep" | "waitsForReview" | "translated" | "lines">): string {
  if (item.problem) return item.problem;
  // First: after trimming there are steps left, but nothing about the video changed.
  // There is little room, and this matters more than that the video is there.
  if (item.exported && item.placesToWatch > 0) return watchText(item.placesToWatch);
  if (item.exported) return item.trimmed ? "Đã xuất video, đã dọn tệp nặng" : "Đã xuất video";
  if (item.waitsForReview) return "Chờ duyệt bản dịch";
  if (item.nextStep === "listen") return "Chưa chép lời";
  if (item.nextStep === "translate") return `Mới dịch ${Math.floor((100 * item.translated) / item.lines)}%`;
  if (item.nextStep === "write") return "Sẵn sàng xuất";
  return item.trimmed ? "Có thay đổi, cần dựng lại giọng" : "Chưa đọc xong";
}

/** Said where a video is renamed. */
export const RENAME_EFFECT = "Video ghi từ bây giờ dùng tên mới. Tệp đã có trên máy giữ nguyên tên.";

export type StateGroup = "waiting" | "open" | "done";

/** The kinds the list of videos can be narrowed to. */
export function groupOf(item: Pick<DubbingSummary, "problem" | "exported" | "waitsForReview">): StateGroup {
  if (item.problem) return "open";
  if (item.exported) return "done";
  return item.waitsForReview ? "waiting" : "open";
}

/** A video was written before for this project, even if the file was later deleted. */
export const hasVideo = (project: Pick<Dubbing, "lastVideo" | "exports">) =>
  project.lastVideo !== null || project.exports.length > 0;

/** There are approved changes that have not been exported into the latest video yet. */
export const hasUnexported = (project: Pick<Dubbing, "waitsForReview" | "exported" | "lastVideo" | "exports">, typed = false) =>
  !project.waitsForReview && hasVideo(project) && (!project.exported || typed);

/** The translation can be read while the user looks at it. */
export const canReadAhead = (project: Pick<Dubbing, "adds" | "waitsForReview" | "videoFound">) =>
  project.waitsForReview && project.videoFound && project.adds !== "subtitles";

/** What is said about that. */
export function aheadText({ done, total }: ReadAhead): string {
  if (done >= total) return "Đã đọc sẵn giọng Việt. Duyệt xong chỉ đọc lại những câu bạn sửa sau đó.";
  return `Đang đọc sẵn trong lúc chờ bạn duyệt: ${done.toLocaleString("vi-VN")}/${total.toLocaleString("vi-VN")} câu. Bạn cứ sửa lời như thường.`;
}

export interface SoundNotice {
  text: string;
  button: string;
  /** `run` also writes a new video next to the original; the others never do. */
  action: "makeSound" | "readAgain" | "run";
}

/** What is said under the player when the sound is missing or old. */
export function soundNotice(project: Pick<Dubbing, "adds" | "waitsForReview" | "trimmed" | "nextStep" | "sound" | "outdatedWords">): SoundNotice | null {
  if (project.adds === "subtitles") return null;
  // The old sound has another translation, and nothing new is read before the approval.
  if (project.waitsForReview) return null;
  if (project.outdatedWords) return { text: "Cách đọc của vài từ đã đổi. Giọng trong video này vẫn đọc theo cách cũ.", button: "Đọc lại câu bị đổi", action: "readAgain" };
  if (project.trimmed) return { text: "Đã dọn tệp nặng. Lời và giọng vẫn còn.", button: "Dựng lại giọng", action: "makeSound" };
  if (project.nextStep === null || project.nextStep === "write") return null;
  if (project.sound) return { text: "Giọng Việt đang phát chưa có thay đổi mới của bạn.", button: "Cập nhật giọng", action: "makeSound" };
  return { text: "Video này chưa làm xong. Phần đã làm vẫn được giữ.", button: "Làm tiếp", action: "run" };
}
