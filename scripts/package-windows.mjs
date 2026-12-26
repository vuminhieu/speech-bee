// Builds the Windows installers into release/: a complete one that needs no network, and, when the
// signing key exists, a small one without engine and models that installed apps update themselves with.
// Usage: npm run package, or npm run package -- --unsigned for installers that are only tried out, without the key.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { components, engine, installedEngineVersion, isPinned, root } from "./ai-components.mjs";
import { isSignedFor, readVersions, releaseNotes, versionProblem } from "./release-checks.mjs";
import { readSigningPassword, runTauri, signingKey, signingPasswordFile } from "./tauri.mjs";
import { checkShippedPrograms, VISUAL_CPP } from "./windows-libraries.mjs";

const tauriDir = join(root, "src-tauri");

function fail(message) {
  console.error(message);
  process.exit(1);
}

if (process.platform !== "win32") fail("Chỉ đóng gói được trên Windows.");
const mixedVersions = versionProblem(readVersions());
if (mixedVersions) fail(mixedVersions);
// Ship exactly what the app was tested with. The downloaded engine archive itself is not packaged.
if (installedEngineVersion() !== engine.version) fail(`Engine không phải ${engine.version}. Chạy: npm run download-ai`);
const models = components.filter((component) => component !== engine).flatMap((component) => component.files);
const wrong = (await Promise.all(models.map(async (file) => ((await isPinned(file)) ? [] : [file.to])))).flat();
if (wrong.length) fail(`Thiếu hoặc sai phiên bản: ${wrong.join(", ")}. Chạy: npm run download-ai`);

// The engine and ONNX Runtime need the Visual C++ runtime, which a fresh Windows may lack.
// Windows looks for it next to each .exe, so both folders get a copy.
const vswhere = join(process.env["ProgramFiles(x86)"], "Microsoft Visual Studio", "Installer", "vswhere.exe");
const redist = execFileSync(vswhere, ["-products", "*", "-find", "VC\\Redist\\MSVC\\*\\x64\\Microsoft.VC*.CRT"], { encoding: "utf8" })
  .split(/\r?\n/)
  .filter(Boolean)
  .at(-1);
if (!redist) fail("Không tìm thấy thư viện Visual C++. Cài Visual Studio Build Tools với phần C++.");
for (const folder of ["app", "engine"]) {
  const target = join(tauriDir, "vc-runtime", folder);
  rmSync(target, { recursive: true, force: true });
  mkdirSync(target, { recursive: true });
  for (const dll of VISUAL_CPP) {
    copyFileSync(join(redist, dll), join(target, dll));
  }
}

const { version, plugins } = JSON.parse(readFileSync(join(tauriDir, "tauri.conf.json"), "utf8"));
const unsigned = process.argv.includes("--unsigned");
const canSign = plugins.updater.pubkey !== "" && !unsigned;
const signing = { TAURI_SIGNING_PRIVATE_KEY: process.env.TAURI_SIGNING_PRIVATE_KEY ?? signingKey };
if (canSign && !process.env.TAURI_SIGNING_PRIVATE_KEY && !existsSync(signingKey)) fail(`Thiếu khóa ký bản cập nhật tại ${signingKey}.`);
const notes = releaseNotes(version);
if (canSign && !notes) fail(`Thêm mục "## ${version}" vào docs/release-notes.md. Người dùng đọc phần này trước khi cập nhật.`);

// Never as an argument: other programs can see those.
const password = process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? readSigningPassword();
if (canSign && password !== null) {
  signing.TAURI_SIGNING_PRIVATE_KEY_PASSWORD = password;
  if (!isPasswordRight()) fail(`Mật khẩu khóa ký không đúng. Sửa trong ${signingPasswordFile}, hoặc để trống tệp đó để nhập tay.`);
}

/** Signs a small file, because the real one is only signed after the long build. */
function isPasswordRight() {
  const folder = mkdtempSync(join(tmpdir(), "speech-bee-sign-"));
  try {
    const file = join(folder, "test.txt");
    writeFileSync(file, "test");
    const { TAURI_SIGNING_PRIVATE_KEY: key, ...rest } = signing;
    const env = existsSync(key) ? { ...rest, TAURI_SIGNING_PRIVATE_KEY_PATH: key, TAURI_SIGNING_PRIVATE_KEY: undefined } : signing;
    return runTauri(["signer", "sign", file], env, "ignore") === 0;
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

const bundles = join(tauriDir, "target", "release", "bundle", "nsis");
const releaseDir = join(root, "release");
const sharedConfig = ["--config", "src-tauri/tauri.package.conf.json"];

/** Makes an installer from the program built before and moves it to release/. */
function bundle(name, config, env) {
  rmSync(bundles, { recursive: true, force: true });
  if (runTauri(["bundle", "--bundles", "nsis", ...sharedConfig, "--config", config], env) !== 0) fail("Đóng gói thất bại, xem lỗi ở trên.");
  const installer = readdirSync(bundles).find((file) => file.endsWith("-setup.exe"));
  if (!installer) fail(`Không thấy bộ cài trong ${bundles}.`);
  const output = join(releaseDir, name);
  copyFileSync(join(bundles, installer), output);
  console.log(`\nBộ cài: ${output} (${Math.round(statSync(output).size / 1e6)} MB)`);
  return join(bundles, installer);
}

process.chdir(root);
mkdirSync(releaseDir, { recursive: true });
if (runTauri(["build", "--no-bundle", ...sharedConfig]) !== 0) fail("Build thất bại, xem lỗi ở trên.");

const { problems, skipped } = checkShippedPrograms({
  engines: join(root, "engines"),
  program: join(tauriDir, "target", "release", "speech-bee.exe"),
  runtime: join(tauriDir, "vc-runtime", "app"),
});
if (problems.length) {
  fail(`Máy mới cài sẽ thiếu thư viện:\n${problems.map((problem) => `  ${problem}`).join("\n")}\nKèm thư viện đó vào bộ cài. Nếu nó có sẵn trong mọi Windows 10 và 11 thì thêm vào scripts/windows-libraries.mjs.`);
}
console.log("Đủ thư viện cho máy mới.");
if (skipped.length) console.log(`Chưa soi ${skipped.join(", ")} vì máy này chưa tải. Tải bằng: npm run download-dubbing`);

bundle(`SpeechBee-${version}-setup.exe`, "src-tauri/tauri.models.conf.json");

if (unsigned) {
  bundle(`SpeechBee-${version}-update.exe`, "{}");
  console.log("Bản cập nhật này không có chữ ký: chỉ để thử, đừng đăng.");
} else if (!canSign) {
  console.log("\nChưa có khóa ký nên không tạo bản cập nhật. Chạy một lần: npm run create-signing-key");
} else {
  // Installed apps fetch this one: it leaves the engine and models on the computer as they are.
  const name = `SpeechBee-${version}-update.exe`;
  const installer = bundle(name, '{"bundle":{"createUpdaterArtifacts":true}}', signing);
  const signature = readFileSync(`${installer}.sig`, "utf8");
  // With another key every installed app would refuse the update.
  if (!isSignedFor(plugins.updater.pubkey, signature, readFileSync(join(releaseDir, name)))) fail("Chữ ký bản cập nhật không khớp khóa công khai trong app.");
  const latest = {
    version,
    notes,
    pub_date: new Date().toISOString(),
    platforms: {
      "windows-x86_64": {
        signature,
        url: `${plugins.updater.endpoints[0].replace("/latest/download/latest.json", `/download/v${version}`)}/${name}`,
      },
    },
  };
  writeFileSync(join(releaseDir, "latest.json"), `${JSON.stringify(latest, null, 2)}\n`);
  console.log("Để đăng lên GitHub, chạy: npm run release. Lệnh đó kiểm tra và đóng gói lại từ đầu.");
}
