import assert from "node:assert/strict";
import { test } from "node:test";
import { startSettings } from "./settings.ts";

const nothing = { theme: null, autoUpdateCheck: null, dubbingVoice: null, textSize: null };

test("without any choice Windows decides and updates are looked for", () => {
  assert.deepEqual(startSettings(undefined, nothing), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, textSize: "normal", toMove: null });
  assert.deepEqual(startSettings(nothing, nothing), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, textSize: "normal", toMove: null });
});

test("saved choices win over those of earlier versions", () => {
  const start = startSettings({ theme: "light", autoUpdateCheck: true, dubbingVoice: "mai_anh", textSize: "large" }, { theme: "dark", autoUpdateCheck: "false" });
  assert.deepEqual(start, { theme: "light", autoUpdateCheck: true, dubbingVoice: "mai_anh", textSize: "large", toMove: null });
});

test("choices of earlier versions are used and moved", () => {
  assert.deepEqual(startSettings(nothing, { theme: "dark", autoUpdateCheck: "false" }), {
    theme: "dark",
    autoUpdateCheck: false,
    dubbingVoice: null,
    textSize: "normal",
    toMove: { theme: "dark", autoUpdateCheck: false, dubbingVoice: null, textSize: null },
  });
  assert.deepEqual(startSettings({ theme: "light", autoUpdateCheck: null, dubbingVoice: null, textSize: null }, { theme: "dark", autoUpdateCheck: "false" }).toMove, {
    theme: null,
    autoUpdateCheck: false,
    dubbingVoice: null,
    textSize: null,
  });
});

test("nonsense from earlier versions is ignored", () => {
  assert.deepEqual(startSettings(nothing, { theme: "purple", autoUpdateCheck: "{" }), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, textSize: "normal", toMove: null });
});
