// Downloads and unpacks the tools and models for dubbing videos, pinned in dubbing-components.json: about 14 GB.
// They are kept apart from ai-components.json because the app works without them and the installer leaves them out.
// Usage: npm run download-dubbing [-- --chinese] [--from <folder that already holds some of the files>]
// With --chinese also what only Chinese videos need: about 1 GB more.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { root } from "./ai-components.mjs";
import { fetchPinnedFiles } from "./fetch-pinned-files.mjs";

if (process.platform !== "win32") {
  console.error("Hiện chỉ có công cụ lồng tiếng cho Windows.");
  process.exit(1);
}
const { from, chinese } = parseArgs({ options: { from: { type: "string" }, chinese: { type: "boolean" } } }).values;
const lists = ["dubbing-components.json", ...(chinese ? ["dubbing-chinese-components.json"] : [])];
const components = lists.flatMap((list) => JSON.parse(readFileSync(join(root, list), "utf8")));
if (!(await fetchPinnedFiles(components, { from: from && resolve(from) }))) process.exit(1);
console.log("Công cụ và mô hình lồng tiếng đã đủ, đúng phiên bản đã ghim.");
