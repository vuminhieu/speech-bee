import assert from "node:assert/strict";
import { test } from "node:test";
import { startSettings } from "./settings.ts";

const nothing = { theme: null, autoUpdateCheck: null, dubbingVoice: null };

test("without any choice Windows decides and updates are looked for", () => {
  assert.deepEqual(startSettings(undefined, nothing), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, toMove: null });
  assert.deepEqual(startSettings(nothing, nothing), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, toMove: null });
});

test("saved choices win over those of earlier versions", () => {
  const start = startSettings({ theme: "light", autoUpdateCheck: true, dubbingVoice: "mai_anh" }, { theme: "dark", autoUpdateCheck: "false" });
  assert.deepEqual(start, { theme: "light", autoUpdateCheck: true, dubbingVoice: "mai_anh", toMove: null });
});

test("choices of earlier versions are used and moved", () => {
  assert.deepEqual(startSettings(nothing, { theme: "dark", autoUpdateCheck: "false" }), {
    theme: "dark",
    autoUpdateCheck: false,
    dubbingVoice: null,
    toMove: { theme: "dark", autoUpdateCheck: false, dubbingVoice: null },
  });
  assert.deepEqual(startSettings({ theme: "light", autoUpdateCheck: null, dubbingVoice: null }, { theme: "dark", autoUpdateCheck: "false" }).toMove, {
    theme: null,
    autoUpdateCheck: false,
    dubbingVoice: null,
  });
});

test("nonsense from earlier versions is ignored", () => {
  assert.deepEqual(startSettings(nothing, { theme: "purple", autoUpdateCheck: "{" }), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, toMove: null });
});
