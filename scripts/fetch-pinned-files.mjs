// Puts pinned files in place: downloads what is missing, checks it and unpacks archives.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, createWriteStream, existsSync, linkSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { Transform } from "node:stream";
import { pipeline } from "node:stream/promises";
import { downloadUrl, isPinned, root } from "./ai-components.mjs";

const PARALLEL_DOWNLOADS = 4;
const ATTEMPTS = 3;
/** The tar that ships with Windows reads ZIP files; the one in Git Bash does not. */
export const tar = join(process.env.SystemRoot ?? "", "System32", "tar.exe");

/**
 * Returns whether every file is in place. Files that are already right are skipped, so it can be run again
 * after a failure or a version change. `from` is a folder that may hold some of the files already.
 */
export async function fetchPinnedFiles(components, { into = root, from } = {}) {
  const queue = components.flatMap((component) => component.files.map((file) => ({ component, file })));
  let complete = true;
  await Promise.all(
    Array.from({ length: PARALLEL_DOWNLOADS }, async () => {
      for (let next = queue.shift(); next; next = queue.shift()) {
        if (!(await ensure(next, into, from))) complete = false;
      }
    }),
  );
  return complete;
}

async function ensure({ component, file }, into, from) {
  try {
    if (!(await isPinned(file, into)) && !(from && (await takeFrom(from, file, into)))) {
      await download(component, file, into);
      console.log(`Đã tải ${file.to}`);
    }
    if (file.unpack) unpack(file, into);
    return true;
  } catch (error) {
    const hint = ["EBUSY", "EPERM", "EACCES"].includes(error.code) ? " Hãy đóng Speech Bee rồi chạy lại." : "";
    console.error(`Không cài được ${file.to}: ${error.message}.${hint}`);
    return false;
  }
}

/** Uses the file in `folder` when it is the pinned one. */
async function takeFrom(folder, file, into) {
  const name = basename(file.to);
  if (!(await isPinned({ ...file, to: name }, folder))) return false;
  const [source, target] = [join(folder, name), join(into, file.to)];
  mkdirSync(dirname(target), { recursive: true });
  rmSync(target, { force: true });
  try {
    // A second name for the same data: models are too large to keep twice.
    linkSync(source, target);
  } catch {
    copyFileSync(source, target);
  }
  console.log(`Đã lấy ${file.to} từ ${folder}`);
  return true;
}

async function download(component, file, into) {
  for (let attempt = 1; ; attempt++) {
    try {
      return await downloadOnce(component, file, into);
    } catch (error) {
      if (attempt === ATTEMPTS) throw error;
    }
  }
}

async function downloadOnce(component, file, into) {
  const target = join(into, file.to);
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

/** Replaces the whole target folder, unless this archive was unpacked there before. */
function unpack({ to, sha256, unpack }, into) {
  const folder = join(into, unpack.to);
  const missingIn = (dir) => unpack.needs.filter((name) => !existsSync(join(dir, name)));
  const note = (dir) => join(dir, ".unpacked-from");
  if (existsSync(note(folder)) && readFileSync(note(folder), "utf8") === sha256 && !missingIn(folder).length) return;
  const [staging, old] = [`${folder}.unpacking`, `${folder}.old`];
  for (const leftover of [staging, old]) rmSync(leftover, { recursive: true, force: true });
  mkdirSync(staging, { recursive: true });
  try {
    execFileSync(tar, ["-xf", join(into, to), "-C", staging, "--strip-components", String(unpack.strip), ...(unpack.only ?? [])]);
    const missing = missingIn(staging);
    if (missing.length) throw new Error(`trong tệp nén không có ${missing.join(", ")}`);
    writeFileSync(note(staging), sha256);
    // Moved aside, not deleted: Windows would delete only part of a folder with a running program in it.
    if (existsSync(folder)) renameSync(folder, old);
    try {
      renameSync(staging, folder);
    } catch (error) {
      if (existsSync(old)) renameSync(old, folder);
      throw error;
    }
  } finally {
    rmSync(staging, { recursive: true, force: true });
  }
  try {
    rmSync(old, { recursive: true, force: true });
  } catch {
    // Still running; the next version removes it.
  }
  console.log(`Đã giải nén vào ${unpack.to}`);
}
