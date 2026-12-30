import assert from "node:assert/strict";
import { test } from "node:test";
import {
  areaBetween,
  bottomPercent,
  describeLook,
  lookToKeep,
  MAX_LOOK_BOTTOM,
  MAX_LOOK_SIZE,
  MIN_LOOK_SIZE,
  nudged,
  PARTS,
  previewCoverMetrics,
  previewSubtitleMarginCss,
  previewTextMetrics,
  SIDE_MARGIN_PERCENT,
  USUAL_COVER,
  USUAL_LOOK,
  withCover,
} from "./dub-look.ts";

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

test("preview text metrics match the four preset sizes, colours, backing styles, and margins", () => {
  assert.equal(PARTS, 288);
  assert.equal(MAX_LOOK_BOTTOM, 244);
  assert.ok(Math.abs(SIDE_MARGIN_PERCENT - 2.6041667) < 1e-4);

  const expectedFonts: [number, number][] = [
    [13, 11.6363],
    [16, 14.3216],
    [20, 17.902],
    [25, 22.3775],
  ];
  for (const [size, expectedFont] of expectedFonts) {
    const metrics = previewTextMetrics({ ...USUAL_LOOK, size });
    assert.equal(metrics.size, size);
    assert.equal(metrics.lineHeightParts, size);
    assert.ok(Math.abs(metrics.fontSizeParts - expectedFont) < 1e-4, `size ${size}: ${metrics.fontSizeParts}`);
  }

  const edges = previewTextMetrics({ ...USUAL_LOOK, size: 16, bottom: 20, colour: "white", behind: "edges" });
  assert.equal(edges.colour, "#FFFFFF");
  assert.equal(edges.background, null);
  assert.equal(edges.strokeParts, 2);
  assert.equal(edges.paddingParts, 0);
  assert.equal(edges.bottomParts, 20);
  assert.equal(previewSubtitleMarginCss(edges.paddingParts), `${SIDE_MARGIN_PERCENT}%`);

  const box = previewTextMetrics({ ...USUAL_LOOK, size: 20, bottom: 20, colour: "yellow", behind: "box" });
  assert.equal(box.colour, "#FFE633");
  assert.equal(box.background, "rgb(0 0 0 / 0.78)");
  assert.equal(box.strokeParts, 0);
  assert.equal(box.paddingParts, 5);
  assert.equal(box.bottomParts, 15);
  assert.equal(previewSubtitleMarginCss(box.paddingParts), `calc(${SIDE_MARGIN_PERCENT}% - ${(5 / 288) * 100}cqh)`);
});

test("preview text metrics clamp out-of-range sizes and bottom offsets", () => {
  const low = previewTextMetrics({ ...USUAL_LOOK, size: 2, bottom: -10 });
  assert.equal(low.size, MIN_LOOK_SIZE);
  assert.equal(low.bottom, 0);

  const high = previewTextMetrics({ ...USUAL_LOOK, size: 900, bottom: 900 });
  assert.equal(high.size, MAX_LOOK_SIZE);
  assert.equal(high.bottom, MAX_LOOK_BOTTOM);

  const nonFinite = previewTextMetrics({ ...USUAL_LOOK, size: Number.NaN, bottom: Number.POSITIVE_INFINITY });
  assert.equal(nonFinite.size, MIN_LOOK_SIZE);
  assert.equal(nonFinite.bottom, 0);
});

test("preview cover metrics clamp bounds and compute blur radius only when not solid", () => {
  const blurred = previewCoverMetrics({ x: 0.1, y: 0.82, width: 0.8, height: 0.12, solid: false, timed: true });
  assert.equal(blurred.leftPercent, 10);
  assert.equal(blurred.topPercent, 82);
  assert.equal(blurred.widthPercent, 80);
  assert.equal(blurred.heightPercent, 12);
  assert.ok(Math.abs(blurred.blurCqh - 2.4) < 1e-9);
  assert.equal(blurred.solid, false);

  const clamped = previewCoverMetrics({ x: 0.9, y: -1, width: 5, height: 0, solid: true, timed: false });
  assert.equal(clamped.leftPercent, 0);
  assert.equal(clamped.topPercent, 0);
  assert.equal(clamped.widthPercent, 100);
  assert.equal(clamped.heightPercent, 2);
  assert.equal(clamped.blurCqh, 0);
  assert.equal(clamped.solid, true);
});
