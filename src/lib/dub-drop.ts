/** What the user dropped on the dubbing screen, besides videos. */

/** Backslashes too, because paths come from Windows. */
const nameAt = (path: string) => Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")) + 1;
const withoutExtension = (path: string) => {
  const dot = path.lastIndexOf(".");
  return dot > nameAt(path) ? path.slice(0, dot) : path;
};

export const isSubtitleFile = (path: string) => /\.(srt|vtt)$/i.test(path);

/** Where the video of a file of subtitles may be: `Tập 1.vi.srt` belongs to `Tập 1.mp4`, `Tập 1.vi.mp4` is asked first. */
export function videosBeside(subtitles: string, extensions: readonly string[]): string[] {
  const name = withoutExtension(subtitles);
  return [...new Set([name, withoutExtension(name)])].flatMap((video) => extensions.map((extension) => `${video}.${extension}`));
}

/** Tells which episodes are missing from what was found. */
export function skippedText(skipped: string[]): string {
  const SHOWN = 3;
  const names = skipped.slice(0, SHOWN).map((path) => path.slice(nameAt(path)));
  const more = skipped.length > SHOWN ? ` và ${skipped.length - SHOWN} mục khác` : "";
  return `Đã bỏ qua ${names.join(", ")}${more}. Ứng dụng chỉ nhận MP4, MOV, MKV, WebM và không mở thư mục con.`;
}
