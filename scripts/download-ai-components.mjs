// Downloads the engine and models pinned in ai-components.json and unpacks the engine.
// Files that are already right are skipped, so it can be run again after a failure or a version change.
// Usage: npm run download-ai
import { execFileSync } from "node:child_process";
import { closeSync, cpSync, existsSync, mkdirSync, openSync, readdirSync, renameSync, rmSync } from "node:fs";
import { join } from "node:path";
import { components, engine, engineFolder, installedEngineVersion, root } from "./ai-components.mjs";
import { fetchPinnedFiles, tar } from "./fetch-pinned-files.mjs";

/** Replaces the program files of the engine. `models/` and `voices/` next to them are not touched. */
function unpackEngine() {
  const program = join(engineFolder, "vieneu.exe");
  for (const inUse of [program, join(engineFolder, "runtime", "onnxruntime.dll")]) {
    // Windows refuses to open a running program for writing.
    if (existsSync(inUse)) closeSync(openSync(inUse, "r+"));
  }
  const staging = join(root, "engines", "unpacked");
  rmSync(staging, { recursive: true, force: true });
  mkdirSync(staging, { recursive: true });
  execFileSync(tar, ["-xf", join(root, engine.files[0].to), "-C", staging]);
  mkdirSync(engineFolder, { recursive: true });
  // The program goes last: its version then tells that everything else is in place.
  rmSync(program, { force: true });
  for (const name of readdirSync(staging).filter((name) => name !== "vieneu.exe")) {
    cpSync(join(staging, name), join(engineFolder, name), { recursive: true });
  }
  renameSync(join(staging, "vieneu.exe"), program);
  rmSync(staging, { recursive: true });
}

if (process.platform !== "win32") {
  console.error("Hiện chỉ có engine cho Windows.");
  process.exit(1);
}
if (!(await fetchPinnedFiles(components))) process.exit(1);

const before = installedEngineVersion();
if (before !== engine.version) {
  try {
    unpackEngine();
  } catch (error) {
    const hint = ["EBUSY", "EPERM", "EACCES"].includes(error.code) ? " Hãy đóng Speech Bee rồi chạy lại." : "";
    console.error(`Không thay được engine: ${error.message}.${hint}`);
    process.exit(1);
  }
  if (installedEngineVersion() !== engine.version) {
    console.error(`Engine vừa giải nén không phải ${engine.version}.`);
    process.exit(1);
  }
  console.log(`Engine: ${before ?? "chưa có"} → ${engine.version}`);
}
console.log("Engine và mô hình đã đủ, đúng phiên bản đã ghim.");
