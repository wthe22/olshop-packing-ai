// The pages typed to reprint: how the owner may write them, and what is refused with nothing added.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { pagesOf, withTyped } = await import("../src/lib/pageRanges.ts");
const { texts } = await import("../src/texts.ts");

const words = texts.reprint;
const listed = [
  { first: 7, last: 7 },
  { first: 11, last: 12 },
];
const read = (typed, before = []) => {
  const ranges = withTyped(typed, 35, before);
  return typeof ranges === "string" ? ranges : ranges.map(({ first, last }) => words.range(first, last));
};

test("commas, spaces and either dash part the pages, which stand in page order", () => {
  const all = ["7", "9", "11–12", "26–27"];
  for (const typed of ["7, 9, 11-12, 26-27", "26-27 7 11-12 9", "7,9,,11 - 12 26 – 27,", " 9;7\t11-12\n26-27 "]) {
    assert.deepEqual(read(typed), all, typed);
  }
  assert.deepEqual(read("1-35"), ["1–35"], "the first and the last page");
  assert.deepEqual(read("8-8"), ["8"], "a range of one page is that page");
  assert.deepEqual(read("  "), []);
});

test("what was in the list stays, the new ones among it", () => {
  assert.deepEqual(read("9, 30-31, 2", listed), ["2", "7", "9", "11–12", "30–31"]);
  assert.deepEqual(listed.length, 2, "the list given is not changed");
  assert.deepEqual(pagesOf(withTyped("9", 35, listed)), [7, 9, 11, 12]);
});

test("one wrong part refuses all of them, and says which", () => {
  const cases = [
    ["7, abc", words.notPages("abc")],
    ["0", words.notPages("0")],
    ["0-4", words.notPages("0-4")],
    ["13-", words.notPages("13-")],
    ["1-2-3", words.notPages("1-2-3")],
    ["7.5", words.notPages("7.5")],
    ["7, 36", words.pastEnd(36, 35)],
    ["30-41", words.pastEnd(41, 35)],
    ["13-6", words.backwards(13, 6)],
    ["9, 9", words.listed(9)],
    ["8-10, 3-8", words.listed(8)],
  ];
  for (const [typed, why] of cases) assert.equal(read(typed), why, typed);
  assert.equal(read("12", listed), words.inRange(12, 11, 12), "the range printed in part is named");
  assert.equal(read("5-8", listed), words.listed(7), "over a page of the list");
  assert.equal(read("12, 41", listed), words.pastEnd(41, 35), "the fault that matters first");
});
