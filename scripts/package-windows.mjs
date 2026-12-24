// Builds the offline Windows installer (app + engine + models) into release/.
// Usage: npm run package
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { runTauri } from "./tauri.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const tauriDir = join(root, "src-tauri");

function fail(message) {
  console.error(message);
  process.exit(1);
}

if (process.platform !== "win32") fail("Chỉ đóng gói được trên Windows.");
for (const needed of [
  "engines/vieneu/vieneu.exe",
  "engines/vieneu/models/vieneu-tts-v3-turbo/speaker_encoder.onnx",
  "models/stt/vietnote-78m/punct/model.int8.onnx",
  "models/stt/viet-asr-86m/encoder.int8.onnx",
]) {
  if (!existsSync(join(root, needed))) fail(`Thiếu ${needed}. Chạy: bash scripts/download-test-assets.sh`);
}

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
  for (const dll of ["msvcp140.dll", "msvcp140_1.dll", "vcruntime140.dll", "vcruntime140_1.dll"]) {
    copyFileSync(join(redist, dll), join(target, dll));
  }
}

process.chdir(root);
if (runTauri(["build", "--bundles", "nsis", "--config", "src-tauri/tauri.package.conf.json"]) !== 0) fail("Đóng gói thất bại, xem lỗi ở trên.");

const { version } = JSON.parse(readFileSync(join(tauriDir, "tauri.conf.json"), "utf8"));
const bundles = join(tauriDir, "target", "release", "bundle", "nsis");
const installer = readdirSync(bundles).find((name) => name.includes(`_${version}_`) && name.endsWith("-setup.exe"));
if (!installer) fail(`Không thấy bộ cài phiên bản ${version} trong ${bundles}.`);
mkdirSync(join(root, "release"), { recursive: true });
const output = join(root, "release", `SpeechBee-${version}-setup.exe`);
copyFileSync(join(bundles, installer), output);
console.log(`\nBộ cài: ${output} (${Math.round(statSync(output).size / 1e6)} MB)`);
