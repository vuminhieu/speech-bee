import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fetchPinnedFiles, tar } from "./fetch-pinned-files.mjs";

const sha256 = (data) => createHash("sha256").update(data).digest("hex");
const component = (...files) => [{ source: "github-release", repo: "someone/something", version: "v1", files }];

/** An empty folder to install into and one that may hold files already; `fetch` answers with `served`. */
function setUp(t, served) {
  const folder = mkdtempSync(join(tmpdir(), "speech-bee-"));
  t.after(() => rmSync(folder, { recursive: true }));
  t.mock.method(console, "log", () => {});
  const errors = t.mock.method(console, "error", () => {});
  const fetched = t.mock.method(globalThis, "fetch", async () => new Response(served));
  const [into, from] = [join(folder, "into"), join(folder, "from")];
  mkdirSync(from);
  return { into, from, fetched: () => fetched.mock.callCount(), errors: () => errors.mock.calls.map((call) => call.arguments[0]).join("\n") };
}

test("a file that is on this machine already is not downloaded", async (t) => {
  const { into, from, fetched } = setUp(t, "never used");
  writeFileSync(join(from, "model.bin"), "model");
  const list = component({ path: "model.bin", to: "models/model.bin", sha256: sha256("model") });
  assert.equal(await fetchPinnedFiles(list, { into, from }), true);
  assert.equal(readFileSync(join(into, "models/model.bin"), "utf8"), "model");
  assert.equal(await fetchPinnedFiles(list, { into }), true);
  assert.equal(fetched(), 0);
});

test("another version on this machine is left alone and the right one downloaded", async (t) => {
  const { into, from, fetched } = setUp(t, "model");
  writeFileSync(join(from, "model.bin"), "older model");
  const list = component({ path: "model.bin", to: "models/model.bin", sha256: sha256("model") });
  assert.equal(await fetchPinnedFiles(list, { into, from }), true);
  assert.equal(readFileSync(join(into, "models/model.bin"), "utf8"), "model");
  assert.equal(readFileSync(join(from, "model.bin"), "utf8"), "older model");
  assert.equal(fetched(), 1);
});

test("a download that is not the pinned file is reported and not kept", async (t) => {
  const { into, errors } = setUp(t, "something else");
  const list = component({ path: "model.bin", to: "models/model.bin", sha256: sha256("model") });
  assert.equal(await fetchPinnedFiles(list, { into }), false);
  assert.match(errors(), /models\/model\.bin.*SHA-256/);
  assert.deepEqual(readdirSync(join(into, "models")), []);
});

test("an archive is unpacked once, only the wanted files, replacing an older copy", { skip: process.platform !== "win32" }, async (t) => {
  const { into, from } = setUp(t);
  mkdirSync(join(from, "tool-1.0/bin"), { recursive: true });
  for (const name of ["tool.exe", "extra.exe"]) writeFileSync(join(from, "tool-1.0/bin", name), name);
  execFileSync(tar, ["-a", "-cf", "tool.zip", "tool-1.0"], { cwd: from });
  const unpack = { to: "engines/tool", strip: 2, only: ["*/bin/tool.exe"], needs: ["tool.exe"] };
  const list = component({ path: "tool.zip", to: "engines/downloads/tool.zip", sha256: sha256(readFileSync(join(from, "tool.zip"))), unpack });
  const program = join(into, "engines/tool/tool.exe");
  mkdirSync(join(into, "engines/tool"), { recursive: true });
  writeFileSync(join(into, "engines/tool/old.dll"), "from an older version");

  assert.equal(await fetchPinnedFiles(list, { into, from }), true);
  assert.equal(readFileSync(program, "utf8"), "tool.exe");
  assert.equal(existsSync(join(into, "engines/tool/extra.exe")), false);
  assert.equal(existsSync(join(into, "engines/tool/old.dll")), false);

  writeFileSync(program, "still here");
  await fetchPinnedFiles(list, { into });
  assert.equal(readFileSync(program, "utf8"), "still here");
  rmSync(program);
  await fetchPinnedFiles(list, { into });
  assert.equal(readFileSync(program, "utf8"), "tool.exe");
});

test("an archive without the expected files is refused", { skip: process.platform !== "win32" }, async (t) => {
  const { into, from, errors } = setUp(t);
  writeFileSync(join(from, "readme.txt"), "nothing useful");
  execFileSync(tar, ["-a", "-cf", "tool.zip", "readme.txt"], { cwd: from });
  const unpack = { to: "engines/tool", strip: 0, needs: ["tool.exe"] };
  const list = component({ path: "tool.zip", to: "engines/downloads/tool.zip", sha256: sha256(readFileSync(join(from, "tool.zip"))), unpack });
  assert.equal(await fetchPinnedFiles(list, { into, from }), false);
  assert.match(errors(), /tool\.exe/);
  assert.equal(existsSync(join(into, "engines/tool")), false);
});

test("a tool that is running can be replaced", { skip: process.platform !== "win32" }, async (t) => {
  const { into, from, errors } = setUp(t);
  writeFileSync(join(from, "tool.exe"), "new version");
  execFileSync(tar, ["-a", "-cf", "tool.zip", "tool.exe"], { cwd: from });
  const unpack = { to: "engines/tool", strip: 0, needs: ["tool.exe"] };
  const list = component({ path: "tool.zip", to: "engines/downloads/tool.zip", sha256: sha256(readFileSync(join(from, "tool.zip"))), unpack });
  const folder = join(into, "engines/tool");
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, "a.dll"), "needed by the running version");
  copyFileSync(process.execPath, join(folder, "tool.exe"));
  const running = spawn(join(folder, "tool.exe"), ["-e", "console.log('ready'); setTimeout(() => {}, 20_000)"], { windowsHide: true });
  const ended = once(running, "exit");
  await once(running.stdout, "data");
  try {
    assert.equal(await fetchPinnedFiles(list, { into, from }), true, errors());
    assert.equal(readFileSync(join(folder, "tool.exe"), "utf8"), "new version");
  } finally {
    running.kill();
    await ended;
  }
});
