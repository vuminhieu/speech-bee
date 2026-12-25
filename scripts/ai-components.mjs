// The AI engine and models the app is built and tested with, as pinned in ai-components.json.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { createReadStream, existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";

export const root = join(dirname(fileURLToPath(import.meta.url)), "..");
export const components = JSON.parse(readFileSync(join(root, "ai-components.json"), "utf8"));
export const engine = components.find((component) => component.id === "vieneu-engine");
export const engineFolder = join(root, "engines", "vieneu");

export function downloadUrl({ source, repo, version }, { path }) {
  if (source === "github-release") return `https://github.com/${repo}/releases/download/${version}/${path}`;
  if (source === "pypi") return `https://files.pythonhosted.org/packages/${path}`;
  return `https://huggingface.co/${repo}/resolve/${version}/${path}`;
}

/** Whether the file exists and is exactly the pinned one. */
export async function isPinned({ to, sha256 }, folder = root) {
  const path = join(folder, to);
  if (!existsSync(path)) return false;
  const hash = createHash("sha256");
  await pipeline(createReadStream(path), hash);
  return hash.digest("hex") === sha256;
}

/** Version of the unpacked engine, such as "v0.2.7"; null when it is missing or does not run. */
export function installedEngineVersion() {
  const { stdout } = spawnSync(join(engineFolder, "vieneu.exe"), ["--version"], { encoding: "utf8", windowsHide: true });
  return stdout?.match(/v\d+\.\d+\.\d+\S*/)?.[0] ?? null;
}
