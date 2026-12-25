// Runs the Tauri CLI with a cleaned PATH: npm run tauri -- <arguments>
// A stray quote in any Windows PATH entry hides every entry after it from the CLI,
// which then reports that Rust is not installed.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** Private key that signs app updates. Never belongs in the repository. */
export const signingKey = join(homedir(), ".tauri", "speech-bee.key");
/** Its password in plain text, for those who do not want to type it each time. Outside the repository like the key. */
export const signingPasswordFile = join(homedir(), ".tauri", "speech-bee-password.txt");

/** `null` without the file or while it is empty: then the CLI asks. */
export function readSigningPassword(file = signingPasswordFile) {
  try {
    // Editors may add a mark at the start and a line break at the end.
    return readFileSync(file, "utf8").replace(/^\uFEFF/, "").replace(/[\r\n]+$/, "") || null;
  } catch (e) {
    if (e.code === "ENOENT") return null;
    throw e;
  }
}

export function runTauri(args, extraEnv = {}, stdio = "inherit") {
  const env = { ...process.env, ...extraEnv };
  if (process.platform === "win32") {
    for (const name of Object.keys(env)) {
      if (name.toLowerCase() === "path") env[name] = env[name].replaceAll('"', "");
    }
  }
  const cli = fileURLToPath(import.meta.resolve("@tauri-apps/cli/tauri.js"));
  return spawnSync(process.execPath, [cli, ...args], { stdio, env }).status ?? 1;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) process.exit(runTauri(process.argv.slice(2)));
