// Finds libraries that Windows programs need but nobody ships. A computer for development has many of them anyway,
// so the installer would only fail on the fresh computer of a user.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

/** The libraries of Visual C++ that come with the app. Keep in step with `RUNTIME` in src-tauri/src/pinned_tools.rs. */
export const VISUAL_CPP = ["msvcp140.dll", "msvcp140_1.dll", "vcruntime140.dll", "vcruntime140_1.dll"];

/** Part of every Windows 10 and 11. Not looked up in System32, where other installers put their libraries too. */
const WINDOWS = new Set(
  `advapi32 avicap32 avrt bcrypt bcryptprimitives cfgmgr32 combase comctl32 crypt32 d2d1 d3d12 dbghelp dwmapi dwrite dxgi
  gdi32 imm32 iphlpapi kernel32 msimg32 msvcrt ncrypt ntdll ole32 oleaut32 psapi secur32 setupapi shell32 shlwapi user32 winmm wldap32 ws2_32`
    .split(/\s+/)
    .map((name) => `${name}.dll`),
);
/** Comes with the driver of the graphics card. Without it llama.cpp works on the processor. */
const OPTIONAL = new Set(["vulkan-1.dll"]);
/** Names that Windows itself resolves, among them the C runtime. */
const isApiSet = (name) => /^(api|ext)-ms-/.test(name);

/** The functions that a program or library takes from others, `{ "a.dll": ["name", "#12"] }`, and those it offers. */
export function readLibrary(data) {
  const header = data.length > 64 ? data.readUInt32LE(60) : data.length;
  if (header + 24 > data.length || data.toString("latin1", header, header + 4) !== "PE\0\0") throw new Error("không phải chương trình Windows");
  const optional = header + 24;
  if (data.readUInt16LE(optional) !== 0x20b) throw new Error("không phải chương trình 64-bit");
  const sections = Array.from({ length: data.readUInt16LE(header + 6) }, (_, i) => {
    const at = optional + data.readUInt16LE(header + 20) + 40 * i;
    return { start: data.readUInt32LE(at + 12), size: data.readUInt32LE(at + 16), offset: data.readUInt32LE(at + 20) };
  });
  const offsetOf = (address) => {
    const section = sections.find(({ start, size }) => address >= start && address < start + size);
    if (!section) throw new Error("bảng thư viện bị hỏng");
    return address - section.start + section.offset;
  };
  const text = (address) => {
    const at = offsetOf(address);
    return data.toString("latin1", at, data.indexOf(0, at));
  };
  /** Address of one of the tables, 0 when there is none. */
  const table = (index) => (index < data.readUInt32LE(optional + 108) ? data.readUInt32LE(optional + 112 + 8 * index) : 0);

  const needs = {};
  // Libraries loaded at the start, and those loaded when first used. Their entries are laid out differently.
  for (const { address, size, name, functions } of [
    { address: table(1), size: 20, name: 12, functions: [0, 16] },
    { address: table(13), size: 32, name: 4, functions: [16] },
  ]) {
    if (!address) continue;
    for (let at = offsetOf(address); data.readUInt32LE(at + name); at += size) {
      const list = functions.map((offset) => data.readUInt32LE(at + offset)).find(Boolean);
      const wanted = (needs[text(data.readUInt32LE(at + name)).toLowerCase()] ??= []);
      for (let entry = offsetOf(list); ; entry += 8) {
        const value = data.readBigUInt64LE(entry);
        if (!value) break;
        // The highest bit marks a function without a name.
        wanted.push(value >> 63n ? `#${value & 0xffffn}` : text(Number(value) + 2));
      }
    }
  }

  const offers = new Set();
  if (table(0)) {
    const at = offsetOf(table(0));
    const [first, count, named] = [16, 20, 24].map((offset) => data.readUInt32LE(at + offset));
    for (let i = 0; i < count; i++) offers.add(`#${first + i}`);
    for (let i = 0; i < named; i++) offers.add(text(data.readUInt32LE(offsetOf(data.readUInt32LE(at + 32)) + 4 * i)));
  }
  return { needs, offers };
}

/** What is missing when these files, as `{ name: data }`, run together on a fresh Windows. One line for each problem. */
export function missingLibraries(files) {
  const libraries = new Map(Object.entries(files).map(([name, data]) => [name.toLowerCase(), readLibrary(data)]));
  const problems = [];
  for (const [name, { needs }] of libraries) {
    for (const [library, functions] of Object.entries(needs)) {
      const shipped = libraries.get(library);
      const lacking = shipped ? functions.filter((wanted) => !shipped.offers.has(wanted)) : [];
      if (lacking.length) problems.push(`${name} cần ${library} bản mới hơn, có hàm ${lacking.slice(0, 3).join(", ")}`);
      if (!shipped && !WINDOWS.has(library) && !OPTIONAL.has(library) && !isApiSet(library)) problems.push(`${name} cần ${library}`);
    }
  }
  return problems;
}

/** Looks at the programs in `folders` together with the files in `extra`, and names the problems after `title`. */
export function checkPrograms(title, folders, extra) {
  const inFolder = (folder) => readdirSync(folder).filter((name) => /\.(exe|dll)$/i.test(name)).map((name) => join(folder, name));
  const paths = [...folders.flatMap(inFolder), ...extra];
  return missingLibraries(Object.fromEntries(paths.map((path) => [basename(path), readFileSync(path)]))).map((problem) => `${title}: ${problem}`);
}

/** Checks everything that runs on the computer of a user. `program` is the built app, `runtime` the folder with the libraries of Visual C++. */
export function checkShippedPrograms({ engines, program, runtime }) {
  const visualCpp = VISUAL_CPP.map((name) => join(runtime, name));
  const vieneu = join(engines, "vieneu");
  const problems = [
    // The app loads ONNX Runtime of the engine into itself.
    ...checkPrograms("Ứng dụng", [join(vieneu, "runtime")], [program, ...visualCpp]),
    // Only what tauri.models.conf.json takes along, not everything in the folder.
    ...checkPrograms("Bộ đọc", [join(vieneu, "runtime")], [join(vieneu, "vieneu.exe"), ...visualCpp]),
  ];
  // Not in the installer, but the app downloads the same versions and gives them its libraries of Visual C++.
  const skipped = [];
  for (const [name, extra] of [["ffmpeg", []], ["llama", []], ["onnxruntime-directml", [program]]]) {
    const folder = join(engines, name);
    if (existsSync(folder)) problems.push(...checkPrograms(name, [folder], [...extra, ...visualCpp]));
    else skipped.push(name);
  }
  return { problems, skipped };
}
