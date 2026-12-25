import type { DeletedVideos } from "./dubbing-api.ts";
import { fileName } from "./format.ts";

/** "“a.mp4” vẫn còn: ổ này không có Thùng rác." */
export const keptText = ({ kept }: Pick<DeletedVideos, "kept">) => kept.map(({ path, reason }) => `“${fileName(path)}” vẫn còn: ${reason}.`).join(" ");

/** "Đã chuyển vào Thùng rác: “a.mp4”, “a.srt”." */
export const trashedText = ({ trashed }: Pick<DeletedVideos, "trashed">) =>
  trashed.length > 0 ? `Đã chuyển vào Thùng rác: ${trashed.map((path) => `“${fileName(path)}”`).join(", ")}.` : "";
