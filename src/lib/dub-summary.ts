/** What was chosen for a video, in a few words. */
import { describeLook } from "./dub-look.ts";
import type { DubbingKind, DubbingSettings, OriginalVoice, SubtitleSource } from "./dubbing-api.ts";
import { fileName } from "./format.ts";

export const KINDS: { id: DubbingKind; name: string }[] = [
  { id: "film", name: "Phim" },
  { id: "talk", name: "Thuyết trình" },
];

export const ORIGINAL_VOICES: { id: OriginalVoice; name: string }[] = [
  { id: "clear", name: "Nghe rõ" },
  { id: "quiet", name: "Vừa" },
  { id: "faint", name: "Khẽ" },
  { id: "removed", name: "Bỏ hẳn" },
];

const nameIn = (list: { id: string; name: string }[], id: string) => (list.find((item) => item.id === id)?.name ?? "").toLowerCase();

export function describeSubtitles({ burnSubtitles, look }: Pick<DubbingSettings, "burnSubtitles" | "look">): string {
  if (!burnSubtitles) return "Lớp rời, bật tắt được khi xem";
  const text = describeLook(look);
  return `In vào hình, ${text[0].toLowerCase()}${text.slice(1)}`;
}

export function describeVoiceChoice({ voice, originalVoice }: Pick<DubbingSettings, "voice" | "originalVoice">, voices: readonly { id: string; name: string }[]): string {
  const name = voices.find(({ id }) => id === voice)?.name ?? "Chưa chọn giọng";
  return `${name}, ${originalVoice === "removed" ? "bỏ hẳn lời gốc" : `lời gốc ${nameIn(ORIGINAL_VOICES, originalVoice)}`}`;
}

export function describeTranslation({ kind, names, notes }: Pick<DubbingSettings, "kind" | "names" | "notes">): string {
  const count = names.filter(({ name, heard }) => name.trim() || heard.trim()).length;
  const kindName = KINDS.find(({ id }) => id === kind)?.name;
  return [kindName, count > 0 ? `${count} tên riêng` : "chưa có tên riêng", notes.trim() && "có ghi chú"].filter(Boolean).join(", ");
}

/** `many` videos each use the file beside them. */
export function describeSubtitleFile(file: SubtitleSource | null, many: boolean, inVideo = false): string {
  if (!file && inVideo) return "Không có, dùng phụ đề trong video";
  if (!file) return "Không có, máy tự nghe";
  const language = file.vietnamese ? "Tiếng Việt" : "Tiếng gốc";
  return `${language}, ${many ? "tệp cùng tên với video" : file.path ? fileName(file.path) : "chưa chọn tệp"}`;
}
