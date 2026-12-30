/** What was chosen for a video, in a few words. */
import { describeLook } from "./dub-look.ts";
import type { AskedWords, DubbingKind, DubbingLanguage, DubbingSettings, OriginalVoice } from "./dubbing-api.ts";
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

const LANGUAGE_LABELS: Record<DubbingLanguage, string> = {
  english: "Tiếng Anh",
  chinese: "Tiếng Trung",
  japanese: "Tiếng Nhật",
};

/** Short description of the chosen words source, matching the unified selector wording. */
export function describeWords(words: AskedWords, filePath: string | null, many: boolean): string {
  switch (words) {
    case "listen":
      return "Nghe từ video";
    case "video":
      return "Phụ đề trong video";
    case "sourceFile":
      return many ? "Tệp tiếng gốc (cùng tên video)" : filePath ? `Tệp tiếng gốc (${fileName(filePath)})` : "Tệp tiếng gốc";
    case "vietnameseFile":
      return many ? "Tệp tiếng Việt (cùng tên video)" : filePath ? `Tệp tiếng Việt (${fileName(filePath)})` : "Tệp tiếng Việt";
  }
}

/** Compact summary shown next to the start button so source language and words source are always visible. */
export function describeStartChoice(language: DubbingLanguage, words: AskedWords | null, filePath: string | null, many: boolean): string {
  return words ? `${LANGUAGE_LABELS[language]} · ${describeWords(words, filePath, many)}` : LANGUAGE_LABELS[language];
}
