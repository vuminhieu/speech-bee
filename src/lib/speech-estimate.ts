/** Longest text read in one go. Keep in step with `MAX_SPEECH_CHARS` in `src-tauri/src/commands.rs`. */
export const MAX_SPEECH_CHARS = 200_000;

/** From this length on, the text gets most of the window. */
export const LONG_TEXT_CHARS = 1_500;

/** Measured with the built-in voices at normal speed. */
const CHARS_PER_SECOND = 17;

export const speechSeconds = (chars: number, speed: number) => chars / CHARS_PER_SECOND / speed;

/** 150 -> "khoảng 3 phút" */
export function roughDuration(seconds: number): string {
  if (seconds < 60) return `khoảng ${Math.max(5, Math.round(seconds / 5) * 5)} giây`;
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `khoảng ${minutes} phút`;
  const rest = minutes % 60;
  return `khoảng ${Math.floor(minutes / 60)} giờ${rest > 0 ? ` ${rest} phút` : ""}`;
}

/** "TP." and "1." do not end a sentence. Same rule as `ends_sentence` in `src-tauri/src/text_chunks.rs`. */
const NOT_AN_END = /(?<![\p{L}\p{N}])(\p{Lu}[\p{L}\p{N}]{0,2}|\p{N}{1,2})\.$/u;

/** Start of the sentence that contains `cursor`. */
export function sentenceStart(text: string, cursor: number): number {
  const startsHere = (at: number) => {
    if (text[at - 1] === "\n") return true;
    if (!/\s/.test(text[at - 1])) return false;
    const before = text.slice(Math.max(0, at - 8), at - 1);
    return /[.!?…]["'”’»)\]]*$/.test(before) && !NOT_AN_END.test(before);
  };
  let start = cursor;
  while (start > 0 && !startsHere(start)) start--;
  return start;
}
