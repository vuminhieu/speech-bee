import assert from "node:assert/strict";
import { test } from "node:test";
import { describeProblem, isAlwaysCovered, lineOf, problemsOf, watchText } from "./dub-check.ts";

const missing = { fault: "lineMissing", from: 760.2, until: 762 } as const;

test("only what was found in the newest video counts", () => {
  const exports = [
    { path: "a.mp4", problems: [missing], alwaysCovered: true },
    { path: "b.mp4", problems: [], alwaysCovered: false },
    { path: "c.mp4", problems: null, alwaysCovered: false },
  ];
  assert.deepEqual(problemsOf({ exports, lastVideo: "a.mp4" }), [missing]);
  assert.deepEqual(problemsOf({ exports, lastVideo: "b.mp4" }), []);
  assert.equal(problemsOf({ exports, lastVideo: "c.mp4" }), null);
  assert.equal(problemsOf({ exports, lastVideo: null }), null);
  assert.deepEqual(["a.mp4", "b.mp4", null].map((lastVideo) => isAlwaysCovered({ exports, lastVideo })), [true, false, false]);
});

test("a problem says when and what", () => {
  assert.deepEqual(describeProblem(missing), { when: "12:40–12:42", what: "Không nghe thấy câu đọc" });
  assert.equal(describeProblem({ fault: "otherPicture", from: 75, until: 75 }).when, "1:15");
  assert.equal(describeProblem({ fault: "unreadable", from: 0, until: 60 }).what, "Không mở được tệp video này");
  assert.equal(watchText(2), "2 chỗ nên xem lại");
});

test("a missing line is found by when it is read", () => {
  const line = (at: number, until: number) => ({ placed: { at, until, speed: 1 } });
  const lines = [line(1, 2), { placed: null }, line(760.2, 762), line(763, 764)];
  assert.equal(lineOf(missing, lines), 2);
  assert.equal(lineOf({ ...missing, fault: "otherSound" }, lines), null);
  assert.equal(lineOf(missing, [line(1, 2)]), null);
});
