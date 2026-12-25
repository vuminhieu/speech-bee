// Downloads and unpacks the tools for downloading videos, pinned in download-components.json, and ffmpeg,
// which is pinned in dubbing-components.json. A yt-dlp that updated itself since stays as it is.
// Usage: npm run download-video-tools
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { root } from "./ai-components.mjs";
import { fetchPinnedFiles } from "./fetch-pinned-files.mjs";

if (process.platform !== "win32") {
  console.error("Hiện chỉ có công cụ tải video cho Windows.");
  process.exit(1);
}
const read = (name) => JSON.parse(readFileSync(join(root, name), "utf8"));
const ffmpeg = read("dubbing-components.json").filter(({ id }) => id === "ffmpeg");
if (!(await fetchPinnedFiles([...read("download-components.json"), ...ffmpeg]))) process.exit(1);
console.log("Công cụ tải video đã đủ.");
