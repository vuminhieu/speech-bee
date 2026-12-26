// Publishes the version on main: checks it, waits for its tests, packages it, uploads a draft, compares the files and
// only then shows it to the users.
// Usage: npm run release, or npm run release -- --check to stop after the checks.
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { createReadStream, readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { pipeline } from "node:stream/promises";
import { setTimeout as sleep } from "node:timers/promises";
import { root } from "./ai-components.mjs";
import { readVersions, releaseNotes, testState, versionProblem } from "./release-checks.mjs";

const TEST_WAIT_MINUTES = 60;
/** Both must have passed for the commit. */
const WORKFLOWS = ["test.yml", "installer.yml"];
const checkOnly = process.argv.includes("--check");

function fail(message) {
  console.error(message);
  process.exit(1);
}

function run(program, args) {
  try {
    return execFileSync(program, args, { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] }).trim();
  } catch (error) {
    return fail(`Lệnh ${program} ${args[0]} ${args[1] ?? ""} thất bại: ${error.message.split("\n", 1)[0]}`);
  }
}
const git = (...args) => run("git", args);
const gh = (...args) => run("gh", args);

/** The commit to release. It must be exactly what is on GitHub, or nobody could tell later what was shipped. */
function checkedCommit() {
  // New files count only where the build would pick them up.
  const changed = [git("status", "--porcelain", "--untracked-files=no"), git("status", "--porcelain", "--", "src", "src-tauri", "scripts")].filter(Boolean).join("\n");
  if (changed) fail(`Còn thay đổi chưa commit:\n${changed}`);
  if (git("branch", "--show-current") !== "main") fail("Chỉ phát hành từ nhánh main.");
  git("fetch", "--quiet", "origin", "main");
  const commit = git("rev-parse", "HEAD");
  if (commit !== git("rev-parse", "origin/main")) fail("main trên máy khác main trên GitHub. Hãy pull hoặc đẩy lên trước.");
  return commit;
}

async function waitForTests(commit, workflow) {
  const end = Date.now() + TEST_WAIT_MINUTES * 60_000;
  for (let told = false; ; told = true) {
    const runs = JSON.parse(gh("run", "list", "--workflow", workflow, "--commit", commit, "--json", "status,conclusion,createdAt"));
    const state = testState(runs);
    if (state === "passed") return;
    if (state === "failed") fail(`Test trên GitHub (${workflow}) không đạt hoặc bị hủy. Không phát hành.`);
    if (Date.now() > end) fail("Chờ test trên GitHub quá lâu. Không phát hành.");
    if (!told) console.log(`Đang chờ test trên GitHub (${workflow})...`);
    await sleep(15_000);
  }
}

/** The release with this tag, drafts too; undefined without one. */
function findRelease(tag) {
  const releases = JSON.parse(gh("release", "list", "--limit", "100", "--json", "tagName,isDraft"));
  return releases.find((release) => release.tagName === tag);
}

async function sha256(path) {
  const hash = createHash("sha256");
  await pipeline(createReadStream(path), hash);
  return hash.digest("hex");
}

const versions = readVersions();
const mixedVersions = versionProblem(versions);
if (mixedVersions) fail(mixedVersions);
const version = versions["package.json"];
const tag = `v${version}`;
const notes = releaseNotes(version);
if (!notes) fail(`Thêm mục "## ${version}" vào docs/release-notes.md.`);
const commit = checkedCommit();
const existing = findRelease(tag);
if (existing && !existing.isDraft) fail(`Bản ${tag} đã phát hành. Hãy tăng số phiên bản.`);
if (git("ls-remote", "--tags", "origin", tag)) fail(`Thẻ ${tag} đã có trên GitHub. Hãy tăng số phiên bản.`);
for (const workflow of WORKFLOWS) await waitForTests(commit, workflow);
console.log(`${tag} (${commit.slice(0, 7)}) đủ điều kiện phát hành.`);
if (checkOnly) process.exit(0);

if (spawnSync(process.execPath, [join(root, "scripts", "package-windows.mjs")], { cwd: root, stdio: "inherit" }).status !== 0) fail("Đóng gói thất bại. Chưa đăng gì.");
if (checkedCommit() !== commit) fail("Mã nguồn đã đổi trong lúc đóng gói. Chưa đăng gì.");
const files = [`SpeechBee-${version}-setup.exe`, `SpeechBee-${version}-update.exe`, "latest.json"].map((name) => join(root, "release", name));
if (JSON.parse(readFileSync(files[2], "utf8")).version !== version) fail("latest.json không phải của bản này. Chưa đăng gì.");

const body = `${notes}\n\n**Cài mới:** tải \`SpeechBee-${version}-setup.exe\`. **Đang dùng bản 0.2.0 trở lên:** cập nhật trong Cài đặt, phần Cập nhật.`;
const about = ["--target", commit, "--title", `Speech Bee ${version}`, "--notes", body];
// A draft left by an attempt that failed is used again.
gh("release", existing ? "edit" : "create", tag, "--draft", ...about);
console.log("Đang tải lên bản nháp...");
gh("release", "upload", tag, ...files, "--clobber");
const { assets } = JSON.parse(gh("release", "view", tag, "--json", "assets"));
if (assets.length !== files.length) fail(`Bản nháp ${tag} có ${assets.length} tệp thay vì ${files.length}. Chưa phát hành.`);
for (const file of files) {
  const uploaded = assets.find((asset) => asset.name === basename(file));
  if (uploaded?.digest !== `sha256:${await sha256(file)}`) fail(`${basename(file)} trên GitHub khác tệp trên máy. Bản nháp chưa phát hành, hãy chạy lại.`);
}
gh("release", "edit", tag, "--draft=false", "--latest");
console.log(`Đã phát hành ${tag}.`);
