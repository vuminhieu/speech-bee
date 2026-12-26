// What must be true before a version may reach the users.
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { root } from "./ai-components.mjs";

/** The version in every file that names it. */
export function readVersions(folder = root) {
  const read = (file) => readFileSync(join(folder, file), "utf8");
  const lock = JSON.parse(read("package-lock.json"));
  return {
    "src-tauri/tauri.conf.json": JSON.parse(read("src-tauri/tauri.conf.json")).version,
    "src-tauri/Cargo.toml": read("src-tauri/Cargo.toml").match(/^version = "(.+)"/m)?.[1],
    "src-tauri/Cargo.lock": read("src-tauri/Cargo.lock").match(/^name = "speech-bee"\r?\nversion = "(.+)"/m)?.[1],
    "package.json": JSON.parse(read("package.json")).version,
    "package-lock.json": lock.version === lock.packages[""].version ? lock.version : undefined,
  };
}

/** `null` when all files name the same version. */
export function versionProblem(versions) {
  if (new Set(Object.values(versions)).size === 1 && Object.values(versions)[0]) return null;
  const list = Object.entries(versions).map(([file, version]) => `  ${file}: ${version ?? "không rõ"}`);
  return `Số phiên bản không khớp nhau:\n${list.join("\n")}`;
}

/** What changed in this version, as the update screen shows it. Empty without a section for it. */
export function releaseNotes(version, text = readFileSync(join(root, "docs", "release-notes.md"), "utf8")) {
  const section = text.split(/^## /m).slice(1).find((part) => part.split(/\r?\n/, 1)[0].trim() === version);
  return section?.slice(section.indexOf("\n")).trim() ?? "";
}

/** State of the newest test run of a commit: "missing", "running", "passed" or "failed". `runs` as `gh run list` gives them. */
export function testState(runs) {
  const newest = runs.toSorted((a, b) => b.createdAt.localeCompare(a.createdAt))[0];
  if (!newest) return "missing";
  if (newest.status !== "completed") return "running";
  return newest.conclusion === "success" ? "passed" : "failed";
}

/** Whether `signature`, from the Tauri CLI, belongs to `data` and to the public key the apps know. Both are in minisign's format. */
export function isSignedFor(publicKey, signature, data) {
  const line = (text, index) => Buffer.from(Buffer.from(text, "base64").toString("utf8").split(/\r?\n/)[index] ?? "", "base64");
  const key = line(publicKey, 1);
  const signed = line(signature, 1);
  // Two bytes for the algorithm, eight for the number of the key, then the key or signature itself.
  if (key.length !== 42 || signed.length !== 74 || signed.toString("latin1", 0, 2) !== "ED") return false;
  if (!key.subarray(2, 10).equals(signed.subarray(2, 10))) return false;
  const ed25519 = createPublicKey({ key: { kty: "OKP", crv: "Ed25519", x: key.subarray(10).toString("base64url") }, format: "jwk" });
  return verify(null, createHash("blake2b512").update(data).digest(), ed25519, signed.subarray(10));
}
