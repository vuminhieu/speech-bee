// Installs the packaged app like a user would and looks whether it works: on a clean computer, as an update of the
// version before, with saved data, and by going through the pages of the complete installer over an installed version. Replaces an installed Speech Bee and its data, so it only runs on GitHub.
// Usage: node scripts/test-installer.mjs <old setup.exe>
import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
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
  const silent = options.includes("/P") ? [] : ["/S"];
  execFileSync(file, [...silent, ...options], { timeout: 300_000 });
}

/** Goes through the pages like a user who only presses Next. Silent installers skip these pages and what they decide. */
async function clickThrough(file, options = [], onStep = () => {}) {
  console.log(`Bấm Next qua các trang của ${file}`);
  const script = join(root, "scripts", "drive-installer.ps1");
  const args = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script, "-Exe", file, "-Untick", "-Seconds", "300", ...options];
  const steps = [];
  for await (const line of createInterface({ input: spawn("powershell", args, { stdio: ["ignore", "pipe", "inherit"] }).stdout })) {
    console.log(line);
    steps.push(JSON.parse(line));
    onStep(steps.at(-1));
  }
  assert.equal(steps.at(-1)?.exit, 0, "bộ cài không xong");
  return steps;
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

/** Installing over an installed version keeps the many gigabytes that the app downloaded. */
async function setupOverInstalled() {
  rmSync(data, { recursive: true, force: true });
  install(oldSetup);
  const folder = registered("InstallLocation");
  // Everything the uninstaller deletes must survive. Small files stand for the downloads.
  const hooks = readFileSync(join(root, "src-tauri", "installer-hooks.nsh"), "utf8");
  const markers = [...hooks.matchAll(/RMDir \/r "\$INSTDIR\\(.+)"/g)].map(([, path]) => join(folder, path, "marker.bin"));
  assert.ok(markers.length > 10, "không đọc được danh sách thư mục từ installer-hooks.nsh");
  for (const marker of markers) {
    mkdirSync(dirname(marker), { recursive: true });
    writeFileSync(marker, "download");
  }
  const check = (how) => {
    assert.deepEqual(markers.filter((marker) => !existsSync(marker)), [], `${how}: đã xóa phần ứng dụng tải về`);
    assert.deepEqual([registered("DisplayVersion"), registered("InstallLocation")], [version, folder], how);
  };
  for (const how of ["cài đè bản đang phát hành", "cài lại đúng bản này"]) {
    const pages = (await clickThrough(setup)).filter((step) => step.press);
    // The last page has the ticks to start the app and for a shortcut.
    const asked = pages.slice(0, -1).filter(({ page, choices }) => choices.length || page.includes("folder="));
    assert.deepEqual(asked, [], `${how}: bộ cài hỏi gỡ bản cũ hoặc đổi thư mục`);
    check(how);
  }
  install(setup, "/P");
  check("cài lại ở chế độ /P");
  // The installer waits until the user has closed the app, and does not end it.
  let over;
  await withApp(async (app) => {
    await readsAloud(app);
    await new Promise((asked, failed) => {
      over = clickThrough(setup, ["-Answer", "4"], (step) => step.box?.includes("đang mở") && asked());
      over.then(() => failed(new Error("bộ cài không hỏi đóng ứng dụng")), failed);
    });
    assert.ok(isRunning(), "bộ cài tự tắt ứng dụng");
  });
  await over;
  check("cài khi ứng dụng đang mở");
  await withApp(readsAloud);
  await uninstall();
  console.log("Đạt: cài đè giữ phần đã tải, gỡ hẳn thì dọn.");
}

// Opens the page to this script. GitHub runs everything as administrator, where WebView2 ignores the environment variable for it.
const policy = "HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments";
execFileSync("reg", ["add", policy, "/v", PROGRAM, "/t", "REG_SZ", "/d", `--remote-debugging-port=${PORT} --remote-allow-origins=*`, "/f"]);
await cleanInstall();
await updateFromBefore();
await uninstall();
await setupOverInstalled();
