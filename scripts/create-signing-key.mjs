// Makes the key that signs app updates, once for the whole life of the app.
// The private key stays in the user's folder; the public one goes into tauri.conf.json.
// Usage: npm run create-signing-key
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { root } from "./ai-components.mjs";
import { runTauri, signingKey } from "./tauri.mjs";

const configPath = join(root, "src-tauri", "tauri.conf.json");
const config = readFileSync(configPath, "utf8");
if (JSON.parse(config).plugins.updater.pubkey) {
  // Installed apps only accept updates signed with the key they know.
  console.error("tauri.conf.json đã có khóa công khai. Không tạo khóa mới, vì các máy đã cài sẽ không cập nhật được nữa.");
  process.exit(1);
}
if (!existsSync(signingKey)) {
  console.log("Hãy đặt một mật khẩu mạnh và lưu vào trình quản lý mật khẩu.\n");
  if (runTauri(["signer", "generate", "--write-keys", signingKey]) !== 0) process.exit(1);
}
const publicKey = readFileSync(`${signingKey}.pub`, "utf8").trim();
writeFileSync(configPath, config.replace('"pubkey": ""', `"pubkey": ${JSON.stringify(publicKey)}`));
console.log(`
Đã ghi khóa công khai vào src-tauri/tauri.conf.json, hãy commit tệp này.
Khóa riêng: ${signingKey}
Sao lưu khóa riêng và mật khẩu ở hai nơi an toàn. Mất một trong hai thì các máy đã cài không cập nhật được nữa.
Không gửi khóa riêng cho ai và không đưa lên Git.`);
