// Downloads the engine and models pinned in ai-components.json and unpacks the engine.
// Files that are already right are skipped, so it can be run again after a failure or a version change.
// Usage: npm run download-ai
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { closeSync, cpSync, createWriteStream, existsSync, mkdirSync, openSync, readdirSync, renameSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { Transform } from "node:stream";
import { pipeline } from "node:stream/promises";
import { components, downloadUrl, engine, engineFolder, installedEngineVersion, isPinned, root } from "./ai-components.mjs";

const PARALLEL_DOWNLOADS = 4;
const ATTEMPTS = 3;

async function download(component, file) {
  const target = join(root, file.to);
  const part = `${target}.part`;
  mkdirSync(dirname(target), { recursive: true });
  const response = await fetch(downloadUrl(component, file));
  if (!response.ok) throw new Error(`máy chủ trả về ${response.status}`);
  const hash = createHash("sha256");
  const hashing = new Transform({
    transform(chunk, _encoding, done) {
      hash.update(chunk);
      done(null, chunk);
    },
  });
  await pipeline(response.body, hashing, createWriteStream(part));
  if (hash.digest("hex") !== file.sha256) {
    rmSync(part);
    throw new Error("sai SHA-256");
  }
  renameSync(part, target);
}

async function ensure({ component, file }) {
  if (await isPinned(file)) return true;
  for (let attempt = 1; ; attempt++) {
    try {
      await download(component, file);
      console.log(`Đã tải ${file.to}`);
      return true;
    } catch (error) {
      if (attempt < ATTEMPTS) continue;
      console.error(`Không tải được ${file.to}: ${error.message}`);
      return false;
    }
  }
}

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
  // The tar that ships with Windows reads ZIP files; the one in Git Bash does not.
  execFileSync(join(process.env.SystemRoot, "System32", "tar.exe"), ["-xf", join(root, engine.files[0].to), "-C", staging]);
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
const queue = components.flatMap((component) => component.files.map((file) => ({ component, file })));
let failed = false;
await Promise.all(
  Array.from({ length: PARALLEL_DOWNLOADS }, async () => {
    for (let next = queue.shift(); next; next = queue.shift()) {
      if (!(await ensure(next))) failed = true;
    }
  }),
);
if (failed) process.exit(1);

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
