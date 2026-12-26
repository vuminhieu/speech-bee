import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { test } from "node:test";
import { isSignedFor, readVersions, releaseNotes, testState, versionProblem } from "./release-checks.mjs";

test("every file of the project names the same version, and it has notes", () => {
  const versions = readVersions();
  assert.equal(Object.keys(versions).length, 5);
  assert.equal(versionProblem(versions), null);
  assert.notEqual(releaseNotes(versions["package.json"]), "");
});

test("a forgotten version is named", () => {
  assert.match(versionProblem({ a: "1.0.1", b: "1.0.0" }), /b: 1\.0\.0/);
  assert.match(versionProblem({ a: "1.0.1", b: undefined }), /b: không rõ/);
  assert.notEqual(versionProblem({ a: undefined, b: undefined }), null);
});

test("notes are those of exactly this version", () => {
  const text = "# Title\r\n\r\n## 1.0.10\r\n\r\n- ten\r\n\r\n## 1.0.1\r\n\r\n- one\r\n";
  assert.equal(releaseNotes("1.0.1", text), "- one");
  assert.equal(releaseNotes("1.0", text), "");
});

test("only the newest test run counts", () => {
  const old = { createdAt: "2026-01-01T00:00:00Z", status: "completed", conclusion: "success" };
  const next = (status, conclusion) => ({ createdAt: "2026-01-02T00:00:00Z", status, conclusion });
  assert.equal(testState([]), "missing");
  assert.equal(testState([old]), "passed");
  assert.equal(testState([old, next("in_progress", "")]), "running");
  assert.equal(testState([old, next("completed", "failure")]), "failed");
  assert.equal(testState([old, next("completed", "cancelled")]), "failed");
});

test("an update must be signed with the key the apps know", () => {
  const make = (id) => {
    const { publicKey, privateKey } = generateKeyPairSync("ed25519");
    const file = (...parts) => Buffer.from(`untrusted comment: x\n${Buffer.concat(parts).toString("base64")}\n`).toString("base64");
    const number = Buffer.alloc(8, id);
    return {
      publicKey: file(Buffer.from("Ed"), number, Buffer.from(publicKey.export({ format: "jwk" }).x, "base64url")),
      sign: (data) => file(Buffer.from("ED"), number, sign(null, createHash("blake2b512").update(data).digest(), privateKey)),
    };
  };
  const [known, sameNumber, other] = [make(1), make(1), make(2)];
  const data = Buffer.from("installer");
  assert.equal(isSignedFor(known.publicKey, known.sign(data), data), true);
  assert.equal(isSignedFor(known.publicKey, known.sign(data), Buffer.from("changed")), false);
  assert.equal(isSignedFor(known.publicKey, sameNumber.sign(data), data), false);
  assert.equal(isSignedFor(known.publicKey, other.sign(data), data), false);
  assert.equal(isSignedFor(known.publicKey, "", data), false);
});
