import assert from "node:assert/strict";
import { test } from "node:test";
import { areaBetween, bottomPercent, describeLook, lookToKeep, nudged, USUAL_COVER, USUAL_LOOK, withCover } from "./dub-look.ts";

test("subtitles move into the covered area and back", () => {
  const covered = withCover(USUAL_LOOK, USUAL_COVER);
  // The area reaches from 6 to 18 per cent above the lower edge.
  assert.ok(bottomPercent(covered) >= 6 && bottomPercent(covered) <= 14, String(bottomPercent(covered)));
  assert.equal(covered.cover?.solid, false);
  assert.equal(withCover(withCover(covered, USUAL_COVER, { solid: true }), { ...USUAL_COVER, y: 0.5 }).cover?.solid, true);
  // New ones only while there is something to cover, and that is kept like the rest.
  assert.equal(covered.cover?.timed, true);
  const always = withCover(covered, USUAL_COVER, { timed: false });
  assert.equal(withCover(always, { ...USUAL_COVER, y: 0.5 }, { solid: true }).cover?.timed, false);
  assert.deepEqual(withCover(covered, null), USUAL_LOOK);
  // A place the user chose without covering anything stays.
  assert.equal(withCover({ ...USUAL_LOOK, bottom: 50 }, null).bottom, 50);
  assert.deepEqual(lookToKeep({ ...covered, colour: "yellow" }), { ...USUAL_LOOK, colour: "yellow" });
});

test("an area can be drawn in any direction and stays in the picture", () => {
  const area = areaBetween({ x: 0.9, y: 1.4 }, { x: 0.1, y: 0.8 });
  assert.deepEqual([area.x, area.y, +area.width.toFixed(3), +area.height.toFixed(3)], [0.1, 0.8, 0.8, 0.2]);
  const click = areaBetween({ x: 1, y: 1 }, { x: 1, y: 1 });
  assert.ok(click.width > 0 && click.x + click.width <= 1 && click.y + click.height <= 1);
});

test("the keyboard moves and resizes the area", () => {
  assert.equal(nudged(USUAL_COVER, "ArrowUp", false)?.y.toFixed(2), "0.81");
  assert.equal(nudged(USUAL_COVER, "ArrowRight", true)?.width.toFixed(2), "0.81");
  assert.equal(nudged({ ...USUAL_COVER, x: 0 }, "ArrowLeft", false)?.x, 0);
  assert.equal(nudged(USUAL_COVER, "a", false), null);
});

test("the look is told in a few words", () => {
  assert.equal(describeLook(USUAL_LOOK), "Chữ vừa, trắng, viền đen");
  assert.match(describeLook(withCover({ ...USUAL_LOOK, size: 20, behind: "box" }, USUAL_COVER)), /^Chữ lớn, trắng, nền đen mờ, có che/);
});
