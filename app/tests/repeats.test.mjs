// The repeated orders after a read: the copies that print the same and are left out by file, the
// changed orders that wait for a pick, the Plan's list of the copies left out, and the file list's
// lines, which follow each file and hold for the list as it stands after a file is taken off or
// added.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";
const { changed, fileLines, leftOutLines, sameLeftOut, settled } = await import("../src/lib/repeats.ts");

const listedFile = (path) => ({ path, name: path.slice(3), sha256: path, size: 1, time: "09:00", pages: 4, used_in_batch: null });

const order = (order_id, copies, kept, { difference = null, picked = false } = {}) => ({
  order_id,
  difference,
  copies: copies.map(([copy, file, page_start]) => ({ copy, file, page_start, courier: "J&T Express", tracking_id: "JY0000001234" })),
  kept,
  picked,
});

// Files 1 and 2: order 102 twice in file 1, order 103 in both, the same each time; order 104 in both,
// printed again with another tracking ID.
const repeats = [
  order("580000000000000102", [[1, 1, 2], [2, 1, 4]], 1),
  order("580000000000000103", [[3, 1, 6], [4, 2, 1]], 3),
  order("580000000000000104", [[5, 1, 7], [6, 2, 2]], 5, { difference: "tracking_id" }),
];

test("copies that print the same are left out by file; a changed order waits for its pick", () => {
  assert.deepEqual(sameLeftOut(repeats), { orders: 2, copies: 2, byFile: [[1, 1], [2, 1]] });
  assert.equal(
    texts.repeats.sameLeftOut(2, 2, [[1, 1], [2, 1]]),
    "2 orders repeat, every copy the same: 2 copies left out (file 1: 1, file 2: 1).",
  );
  assert.deepEqual(changed(repeats).map((item) => item.order_id), ["580000000000000104"]);
  assert.equal(settled(repeats), false, "the first copy kept is no pick");
  const picked = repeats.map((item) => (item.difference ? { ...item, kept: null, picked: true } : item));
  assert.equal(settled(picked), true, "left out is a pick too");
  assert.equal(settled(repeats.slice(0, 2)), true, "nothing changed, nothing to pick");
});

test("the Plan's list of copies left out names the copy kept, or none", () => {
  assert.deepEqual(leftOutLines(repeats.slice(0, 2)), [
    "580000000000000102 · file 1 p. 4 · the copy in file 1 p. 2 stays",
    "580000000000000103 · file 2 p. 1 · the copy in file 1 p. 6 stays",
  ]);
  assert.deepEqual(leftOutLines([{ ...repeats[2], kept: null, picked: true }]), [
    "580000000000000104 · file 1 p. 7 · every copy left out",
    "580000000000000104 · file 2 p. 2 · every copy left out",
  ]);
});

// Read from files a, b, c, d: order 201 in a and b, 202 in b and c, 203 twice in d.
const spread = [
  order("580000000000000201", [[1, 1, 1], [2, 2, 1]], 1),
  order("580000000000000202", [[3, 2, 2], [4, 3, 1]], 3),
  order("580000000000000203", [[5, 4, 1], [6, 4, 2]], 5),
];
const read = ["C:/a.pdf", "C:/b.pdf", "C:/c.pdf", "C:/d.pdf"];
const lines = (listed) => Object.fromEntries(fileLines(spread, read, listed.map(listedFile)).entries());

test("a file taken off takes its repeats along; the rest stay, numbered as the list now stands", () => {
  const twice = texts.repeats.alsoIn(1, []);
  assert.equal(twice, "1 order twice in this file");
  assert.deepEqual(
    [texts.repeats.alsoIn(12, [2]), texts.repeats.alsoIn(1, [1, 3])],
    ["12 orders also in file 2", "1 order also in files 1 and 3"],
  );
  assert.deepEqual(lines(read), {
    "C:/a.pdf": texts.repeats.alsoIn(1, [2]),
    "C:/b.pdf": texts.repeats.alsoIn(2, [1, 3]),
    "C:/c.pdf": texts.repeats.alsoIn(1, [2]),
    "C:/d.pdf": twice,
  });
  assert.deepEqual(lines(["C:/b.pdf", "C:/c.pdf", "C:/d.pdf"]), {
    "C:/b.pdf": texts.repeats.alsoIn(1, [2]),
    "C:/c.pdf": texts.repeats.alsoIn(1, [1]),
    "C:/d.pdf": twice,
  }, "a's order has one copy left: no repeat");
  assert.deepEqual(lines(["C:/a.pdf", "C:/c.pdf", "C:/d.pdf"]), { "C:/d.pdf": twice }, "without b no order of a or c repeats");
  assert.deepEqual(lines(["C:/0.pdf", ...read]), {
    "C:/a.pdf": texts.repeats.alsoIn(1, [3]),
    "C:/b.pdf": texts.repeats.alsoIn(2, [2, 4]),
    "C:/c.pdf": texts.repeats.alsoIn(1, [3]),
    "C:/d.pdf": twice,
  }, "a file added ahead moves the numbers");
});

test("a changed order's words", () => {
  assert.deepEqual(
    [texts.repeats.difference("tracking_id"), texts.repeats.copy(3, 12)],
    ["Differs: the tracking ID", "File 3 p. 12"],
  );
  assert.equal(texts.plan.leftOut(14), "14 copies left out ▸");
});
