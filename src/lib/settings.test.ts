import assert from "node:assert/strict";
import { test } from "node:test";
import { startSettings } from "./settings.ts";
import { USUAL_LOOK } from "./dub-look.ts";

const usual = { kind: "film", originalVoice: "quiet", adds: "both", burnSubtitles: true, look: USUAL_LOOK } as const;
const talk = { kind: "talk", originalVoice: "removed", adds: "voice", burnSubtitles: false, look: USUAL_LOOK } as const;
const remembered = { language: "chinese", words: "video" } as const;
const nothing = { theme: null, autoUpdateCheck: null, dubbingVoice: null, textSize: null, motion: null, dubbingChoices: null, dubbingStart: null };

test("without any choice Windows decides and updates are looked for", () => {
  assert.deepEqual(startSettings(undefined, nothing), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, textSize: "normal", motion: "system", dubbingChoices: usual, dubbingStart: null, toMove: null });
  assert.deepEqual(startSettings(nothing, nothing), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, textSize: "normal", motion: "system", dubbingChoices: usual, dubbingStart: null, toMove: null });
});

test("saved choices win over those of earlier versions", () => {
  const start = startSettings({ theme: "light", autoUpdateCheck: true, dubbingVoice: "mai_anh", textSize: "large", motion: "full", dubbingChoices: talk, dubbingStart: remembered }, { theme: "dark", autoUpdateCheck: "false" });
  assert.deepEqual(start, { theme: "light", autoUpdateCheck: true, dubbingVoice: "mai_anh", textSize: "large", motion: "full", dubbingChoices: talk, dubbingStart: remembered, toMove: null });
});

test("choices of earlier versions are used and moved", () => {
  assert.deepEqual(startSettings(nothing, { theme: "dark", autoUpdateCheck: "false" }), {
    theme: "dark",
    autoUpdateCheck: false,
    dubbingVoice: null,
    textSize: "normal", motion: "system", dubbingChoices: usual, dubbingStart: null,
    toMove: { theme: "dark", autoUpdateCheck: false, dubbingVoice: null, textSize: null, motion: null, dubbingChoices: null, dubbingStart: null },
  });
  assert.deepEqual(startSettings({ theme: "light", autoUpdateCheck: null, dubbingVoice: null, textSize: null, motion: null, dubbingChoices: null, dubbingStart: null }, { theme: "dark", autoUpdateCheck: "false" }).toMove, {
    theme: null,
    autoUpdateCheck: false,
    dubbingVoice: null,
    textSize: null, motion: null, dubbingChoices: null, dubbingStart: null,
  });
});

test("nonsense from earlier versions is ignored", () => {
  assert.deepEqual(startSettings(nothing, { theme: "purple", autoUpdateCheck: "{" }), { theme: "system", autoUpdateCheck: true, dubbingVoice: null, textSize: "normal", motion: "system", dubbingChoices: usual, dubbingStart: null, toMove: null });
});
