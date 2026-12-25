import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { readSigningPassword } from "./tauri.mjs";

test("the password is what was typed, without what editors add", () => {
  const folder = mkdtempSync(join(tmpdir(), "speech-bee-"));
  const file = join(folder, "password.txt");
  try {
    assert.equal(readSigningPassword(file), null);
    writeFileSync(file, "\r\n");
    assert.equal(readSigningPassword(file), null);
    writeFileSync(file, "\uFEFF mật khẩu \r\n");
    assert.equal(readSigningPassword(file), " mật khẩu ");
  } finally {
    rmSync(folder, { recursive: true });
  }
});
