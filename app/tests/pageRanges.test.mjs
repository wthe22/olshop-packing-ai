// The pages typed to reprint: how the owner may write them, and what is refused with nothing added.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { pagesOf, withTyped, withoutPage } = await import("../src/lib/pageRanges.ts");
const { texts } = await import("../src/texts.ts");

const words = texts.reprint;
const listed = [
  { first: 7, last: 7 },
  { first: 11, last: 12 },
];
const read = (typed, before = []) => {
  const ranges = withTyped(typed, 35, before);
  if (typeof ranges === "function") return ranges(words.notAdded);
  return ranges.map(({ first, last }) => words.range(first, last));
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

test("a range with no first page starts at 1, one with no last page runs to the end", () => {
  assert.deepEqual(read("7-"), ["7–35"]);
  assert.deepEqual(read("-3"), ["1–3"]);
  assert.deepEqual(read("30-, 7, -3, 11-12"), ["1–3", "7", "11–12", "30–35"]);
  assert.deepEqual(read("–3; 30–"), ["1–3", "30–35"]);
  assert.deepEqual(read("30- 7"), ["7", "30–35"], "a space parts what would run backwards");
  assert.deepEqual(read("7 -3"), ["1–3", "7"]);
  assert.deepEqual([read("7- 9"), read("7 -9")], [["7–9"], ["7–9"]], "and joins what does not");
  assert.deepEqual([read("35-"), read("-1")], [["35"], ["1"]], "one page");
});

test("what was in the list stays, the new ones among it", () => {
  assert.deepEqual(read("9, 30-31, 2", listed), ["2", "7", "9", "11–12", "30–31"]);
  assert.deepEqual(listed.length, 2, "the list given is not changed");
  assert.deepEqual(pagesOf(withTyped("9", 35, listed)), [7, 9, 11, 12]);
});

test("a page taken out of a range leaves what stands before it and after it", () => {
  const ranges = [
    { first: 7, last: 7 },
    { first: 30, last: 35 },
  ];
  const without = (page, from = ranges) => withoutPage(from, page).map(({ first, last }) => words.range(first, last));
  const cases = [
    [7, ["30–35"]],
    [30, ["7", "31–35"]],
    [35, ["7", "30–34"]],
    [32, ["7", "30–31", "33–35"]],
    [31, ["7", "30", "32–35"]],
    [12, ["7", "30–35"]],
  ];
  for (const [page, left] of cases) assert.deepEqual(without(page), left, `page ${page}`);
  assert.deepEqual(without(12, [{ first: 11, last: 12 }]), ["11"]);
});

test("one wrong part refuses all of them, and says which", () => {
  const cases = [
    ["7, abc", words.notPages("abc")],
    ["0", words.notPages("0")],
    ["0-4", words.notPages("0-4")],
    ["-", words.notPages("-")],
    ["0-", words.notPages("0-")],
    ["-0", words.notPages("-0")],
    ["1-2-3", words.notPages("1-2-3")],
    ["7.5", words.notPages("7.5")],
    ["7, 36", words.pastEnd(36, 35)],
    ["30-41", words.pastEnd(41, 35)],
    ["41-", words.pastEnd(41, 35)],
    ["-41", words.pastEnd(41, 35)],
    ["13-6", words.backwards(13, 6)],
    ["13 - 6", words.backwards(13, 6)],
    ["9, 9", words.typedTwice(9)],
    ["8-10, 3-8", words.typedTwice(8)],
    ["7, 5-", words.typedTwice(7)],
  ];
  const said = (why) => why(words.notAdded);
  for (const [typed, why] of cases) assert.equal(read(typed), said(why), typed);
  assert.equal(read("12", listed), said(words.inRange(12, 11, 12)), "the range printed in part is named");
  assert.equal(read("5-8", listed), said(words.listed(7)), "over a page of the list");
  assert.equal(read("12, 41", listed), said(words.pastEnd(41, 35)), "the fault that matters first");
});
