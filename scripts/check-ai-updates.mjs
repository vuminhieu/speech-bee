// Compares the versions pinned in ai-components.json and Cargo.toml with the newest ones published.
// It only reports: a new version has to be tried with the app before it is pinned.
// Usage: npm run check-updates
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { components, root } from "./ai-components.mjs";

async function getJson(url, options = {}) {
  const response = await fetch(url, { ...options, headers: { "User-Agent": "ai-component-check" }, signal: AbortSignal.timeout(20_000) });
  if (!response.ok) throw new Error(`${new URL(url).host} trả về ${response.status}`);
  return response.json();
}

function licenseNote(pinned, current) {
  return current && current.toLowerCase() !== pinned.toLowerCase() ? [`GIẤY PHÉP ĐỔI: ${pinned} → ${current}`] : [];
}

async function checkRelease({ repo, version, license, files }) {
  const [release, info] = await Promise.all([
    getJson(`https://api.github.com/repos/${repo}/releases/latest`),
    getJson(`https://api.github.com/repos/${repo}`),
  ]);
  const notes = licenseNote(license, info.license?.spdx_id);
  if (release.tag_name !== version) {
    const unchanged = files.every(({ path, sha256 }) => release.assets.find((a) => a.name === path)?.digest === `sha256:${sha256}`);
    notes.push(`Bản mới ${release.tag_name}${unchanged ? ", nhưng tệp app dùng không đổi" : ""}: ${release.html_url}`);
  }
  return { version, notes };
}

async function checkModel({ repo, version, license, files, authorModelsSeenUntil }) {
  const api = "https://huggingface.co/api/models";
  const pathsQuery = () => ({ method: "POST", body: new URLSearchParams(files.map(({ path }) => ["paths", path])) });
  const author = repo.split("/")[0];
  const [pinned, current, info, models] = await Promise.all([
    getJson(`${api}/${repo}/paths-info/${version}`, pathsQuery()),
    getJson(`${api}/${repo}/paths-info/main`, pathsQuery()),
    getJson(`${api}/${repo}`),
    authorModelsSeenUntil ? getJson(`${api}?author=${author}&sort=createdAt&direction=-1&limit=20`) : [],
  ]);
  const notes = licenseNote(license, info.cardData?.license);
  // New commits often touch only the description, so the files themselves are compared.
  const oids = new Map(current.map(({ path, oid }) => [path, oid]));
  const changed = pinned.filter(({ path, oid }) => oids.get(path) !== oid).map(({ path }) => path);
  if (changed.length) notes.push(`Tệp đã đổi (${changed.join(", ")}): https://huggingface.co/${repo}/commits/main`);
  // A new generation usually comes as a separate model from the same author.
  for (const { id, createdAt } of models) {
    if (createdAt.slice(0, 10) > authorModelsSeenUntil) notes.push(`Mô hình khác của tác giả: https://huggingface.co/${id}`);
  }
  return { version: version.slice(0, 8), notes };
}

async function checkSherpa() {
  const version = readFileSync(join(root, "src-tauri", "Cargo.toml"), "utf8").match(/^sherpa-onnx = "=(.+)"$/m)[1];
  const { crate } = await getJson("https://crates.io/api/v1/crates/sherpa-onnx");
  const newest = crate.max_stable_version;
  return { version, notes: newest === version ? [] : [`Bản mới ${newest}: https://github.com/k2-fsa/sherpa-onnx/releases/tag/v${newest}`] };
}

const checks = [
  ...components.map((component) => [component.name, () => (component.source === "github-release" ? checkRelease : checkModel)(component)]),
  ["Thư viện chép lời sherpa-onnx", checkSherpa],
];
const results = await Promise.allSettled(checks.map(([, check]) => check()));
let updates = 0;
results.forEach(({ value, reason }, i) => {
  const [name] = checks[i];
  if (reason) {
    process.exitCode = 1;
    console.log(`?  ${name}: không kiểm tra được (${reason.message})`);
    return;
  }
  if (value.notes.length) updates++;
  console.log(`${value.notes.length ? "!" : "✓"}  ${name} (${value.version})`);
  for (const note of value.notes) console.log(`     ${note}`);
});
console.log(updates ? `\n${updates} thành phần cần xem. Cách nâng cấp: docs/development-guide.md` : "\nKhông thấy bản mới ở những nguồn đã kiểm tra được.");
