// Installs the packaged app like a user would and looks whether it works: once on a clean computer, and once as an
// update of the version before, with saved data. Replaces an installed Speech Bee and its data, so it only runs on GitHub.
// Usage: node scripts/test-installer.mjs <old setup.exe>
import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { existsSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { root } from "./ai-components.mjs";
import { readVersions } from "./release-checks.mjs";

if (process.env.GITHUB_ACTIONS !== "true") {
  console.error("Bài thử này xóa Speech Bee đang cài và dữ liệu của nó, nên chỉ chạy trên GitHub Actions.");
  process.exit(1);
}

const PORT = 9333;
const PROGRAM = "speech-bee.exe";
const REGISTRY = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Speech Bee";
const data = join(process.env.LOCALAPPDATA, "vn.speechbee.desktop");
const version = readVersions()["package.json"];
const setup = join(root, "release", `SpeechBee-${version}-setup.exe`);
const update = join(root, "release", `SpeechBee-${version}-update.exe`);
const oldSetup = process.argv[2];

async function until(what, seconds, check) {
  let problem;
  for (const end = Date.now() + seconds * 1000; Date.now() < end; await sleep(500)) {
    try {
      const found = await check();
      if (found) return found;
    } catch (error) {
      problem = error;
    }
  }
  throw new Error(`${what}: không xong trong ${seconds} giây`, { cause: problem });
}

const isRunning = () => execFileSync("tasklist", ["/FI", `IMAGENAME eq ${PROGRAM}`, "/NH"], { encoding: "utf8" }).includes(PROGRAM);

function registered(name) {
  const { stdout } = spawnSync("reg", ["query", REGISTRY, "/v", name], { encoding: "utf8" });
  return stdout.match(/REG_SZ\s+(.*?)\s*$/m)?.[1].replaceAll('"', "");
}

function install(file, ...options) {
  console.log(`Cài ${file} ${options.join(" ")}`);
  execFileSync(file, ["/S", ...options], { timeout: 300_000 });
}

async function uninstall() {
  const folder = registered("InstallLocation");
  execFileSync(join(folder, "uninstall.exe"), ["/S"], { timeout: 120_000 });
  // The uninstaller goes on in a copy of itself.
  await until("Gỡ ứng dụng", 120, () => !existsSync(folder) && !registered("InstallLocation"));
}

/** Opens the installed app, lets `work` call its commands from the page, and closes it like the user would. */
async function withApp(work) {
  const folder = registered("InstallLocation");
  spawn(join(folder, PROGRAM), { cwd: folder, detached: true, stdio: "ignore" }).unref();
  const page = await until("Mở ứng dụng", 90, async () => {
    const pages = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
    return pages.find((target) => target.type === "page" && target.url.includes("tauri"));
  });
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = () => reject(new Error("Không nối được vào trang của ứng dụng"));
  });
  let calls = 0;
  const run = (expression) =>
    new Promise((resolve, reject) => {
      const id = ++calls;
      const timer = setTimeout(() => reject(new Error(`Quá lâu: ${expression}`)), 180_000);
      const answer = ({ data: text }) => {
        const message = JSON.parse(text);
        if (message.id !== id) return;
        clearTimeout(timer);
        socket.removeEventListener("message", answer);
        const { result, exceptionDetails } = message.result ?? {};
        if (message.error || exceptionDetails) reject(new Error(JSON.stringify(message.error ?? exceptionDetails)));
        else resolve(result.value);
      };
      socket.addEventListener("message", answer);
      socket.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } }));
    });
  const call = (command, args = {}) => run(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  await until("Vẽ giao diện", 60, () => run("document.querySelectorAll('#root button').length > 3"));
  await work({ run, call });
  socket.close();
  execFileSync("taskkill", ["/IM", PROGRAM]);
  await until("Đóng ứng dụng", 30, () => !isRunning());
}

/** The engine, the models and saving work. */
async function readsAloud({ run, call }) {
  const status = await call("app_status");
  assert.ok(status.ttsInstalled, "thiếu bộ đọc");
  assert.ok(status.sttInstalled.length > 0, "thiếu mô hình chép lời");
  const { voices } = await call("list_voices");
  assert.ok(voices.length > 0, "không có giọng nào");
  const speech = await run(`(() => {
    const internals = window.__TAURI_INTERNALS__;
    const onProgress = "__CHANNEL__:" + internals.transformCallback(() => {});
    return internals.invoke("synthesize", { text: "Xin chào, đây là bài thử.", voice: ${JSON.stringify(voices[0].id)}, speed: 1, saveAs: "Thử", onProgress });
  })()`);
  console.log("Đã đọc:", JSON.stringify(speech).slice(0, 200));
  const readings = await call("list_readings", { limit: 200 });
  assert.equal(readings.notice, null);
  assert.ok(readings.total > 0, "bản đọc không được lưu");
  return readings.total;
}

const log = () => readFileSync(join(data, "logs", "app.log"), "utf8");

async function cleanInstall() {
  rmSync(data, { recursive: true, force: true });
  install(setup);
  assert.equal(registered("DisplayVersion"), version);
  await withApp(async (app) => {
    await readsAloud(app);
    await app.run('setTimeout(() => { throw new Error("log test"); }), 0');
    await until("Ghi nhật ký", 10, () => log().includes(" page Error: log test"));
  });
  assert.match(log(), /^\S+ started .*\n[^]*\n\S+ closed \n$/);
  assert.ok(!log().includes("cut-off"));
  await uninstall();
  console.log("Đạt: cài mới, đọc, gỡ.");
}

async function updateFromBefore() {
  rmSync(data, { recursive: true, force: true });
  install(oldSetup);
  const before = registered("DisplayVersion");
  let readings;
  await withApp(async (app) => {
    readings = await readsAloud(app);
    await app.call("save_word", { word: { id: null, written: "Zyxwv", spoken: "nâng cấp", english: false, enabled: true } });
  });
  // As the app starts it, only without a window.
  install(update, "/UPDATE");
  assert.equal(registered("DisplayVersion"), version);
  await withApp(async (app) => {
    const saved = await app.call("list_readings", { limit: 200 });
    assert.deepEqual([saved.total, saved.notice], [readings, null], "bản đọc cũ không còn đủ");
    const { words, notice } = await app.call("list_words");
    assert.equal(notice, null);
    assert.ok(words.some((word) => word.written === "Zyxwv"), "từ đã thêm không còn");
    await readsAloud(app);
  });
  console.log(`Đạt: nâng từ ${before} lên ${version}, dữ liệu còn đủ.`);
}

// Opens the page to this script. GitHub runs everything as administrator, where WebView2 ignores the environment variable for it.
const policy = "HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments";
execFileSync("reg", ["add", policy, "/v", PROGRAM, "/t", "REG_SZ", "/d", `--remote-debugging-port=${PORT} --remote-allow-origins=*`, "/f"]);
await cleanInstall();
await updateFromBefore();
