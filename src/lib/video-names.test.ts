import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { clashes, compareEpisodes, digitsFor, episodeFrom, episodeTitle, safeFileName } from "./video-names.ts";

/** The app writes the files by the same cases, see `src-tauri/src/dubbing/video_names.rs`. */
const cases = JSON.parse(readFileSync(new URL("../../src-tauri/tests/fixtures/video-names.json", import.meta.url), "utf8"));

test("a name becomes one that Windows takes", () => {
  for (const { typed, safe } of cases.safe) assert.equal(safeFileName(typed), safe, JSON.stringify(typed));
});

test("what is typed as an episode is understood or refused", () => {
  for (const { typed, episode } of cases.episodes) assert.equal(episodeFrom(typed), episode, JSON.stringify(typed));
});

test("episodes that share a number clash", () => {
  for (const { a, b, clash } of cases.clashes) assert.deepEqual([clashes(a, b), clashes(b, a)], [clash, clash], `${a}, ${b}`);
});

test("episodes are called by their film and number", () => {
  for (const { episodes, digits } of cases.digits) assert.equal(digitsFor(episodes), digits, episodes.join());
  for (const { film, episode, digits, title } of cases.titles) assert.equal(episodeTitle(film, episode, digits), title);
});

test("episodes are sorted by their numbers", () => {
  assert.deepEqual(["10", "8", "7-8", "2", "7.5", "7"].sort(compareEpisodes), ["2", "7", "7-8", "7.5", "8", "10"]);
});
