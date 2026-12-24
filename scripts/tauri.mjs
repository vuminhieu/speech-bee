// Runs the Tauri CLI with a cleaned PATH: npm run tauri -- <arguments>
// A stray quote in any Windows PATH entry hides every entry after it from the CLI,
// which then reports that Rust is not installed.
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

export function runTauri(args) {
  const env = { ...process.env };
  if (process.platform === "win32") {
    for (const name of Object.keys(env)) {
      if (name.toLowerCase() === "path") env[name] = env[name].replaceAll('"', "");
    }
  }
  const cli = fileURLToPath(import.meta.resolve("@tauri-apps/cli/tauri.js"));
  return spawnSync(process.execPath, [cli, ...args], { stdio: "inherit", env }).status ?? 1;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) process.exit(runTauri(process.argv.slice(2)));
