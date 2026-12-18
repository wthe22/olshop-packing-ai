// The repeated orders after a read: the copies that print the same and are left out, the changed
// orders that wait for a pick, the list of the copies left out, the file list's lines, which follow
// each file and hold for the list as it stands after a file is taken off or added, and the orders
// saved on the dates before, one row each.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";
const { changed, earlierOrders, fileLines, leftOutLines, same, settled } = await import(
  "../src/lib/repeats.ts"
);

const listedFile = (path) => ({ path, name: path.slice(3), sha256: path, size: 1, time: "09:00", pages: 4, used_in_batch: null });

const order = (order_id, copies, kept, { difference = null, picked = false, saved = null } = {}) => ({
  order_id,
  difference,
  copies: copies.map(([copy, file, page_start, page_end = page_start]) => ({
    copy,
    file,
    page_start,
    page_end,
    courier: "J&T Express",
    tracking_id: "JY0000001234",
  })),
  kept,
  picked,
  saved,
});

// Files 1 and 2: order 102 twice in file 1 (two pages the second time), order 103 in both, the same
// each time; order 104 in both, printed again with another tracking ID.
const names = ["labels-1.pdf", "labels-2.pdf"];
const repeats = [
  order("580000000000000102", [[1, 1, 2], [2, 1, 4, 5]], 1),
  order("580000000000000103", [[3, 1, 6], [4, 2, 1]], 3),
  order("580000000000000104", [[5, 1, 7], [6, 2, 2]], 5, { difference: "tracking_id" }),
];

test("copies that print the same are left out; a changed order waits for its pick", () => {
  assert.deepEqual(
    leftOutLines(same(repeats), names),
    [
      "580000000000000102 · labels-1.pdf p. 4–5 · the copy in labels-1.pdf p. 2 stays",
      "580000000000000103 · labels-2.pdf p. 1 · the copy in labels-1.pdf p. 6 stays",
    ],
    "the changed order is not among them",
  );
  assert.deepEqual(changed(repeats).map((item) => item.order_id), ["580000000000000104"]);
  assert.equal(settled(repeats), false, "the first copy kept is no pick");
  const picked = repeats.map((item) => (item.difference ? { ...item, kept: null, picked: true } : item));
  assert.equal(settled(picked), true, "left out is a pick too");
  assert.equal(settled(repeats.slice(0, 2)), true, "nothing changed, nothing to pick");
});

test("the Plan's list of copies left out names the copy kept, or none", () => {
  assert.deepEqual(leftOutLines(repeats.slice(0, 2), names), [
    "580000000000000102 · labels-1.pdf p. 4–5 · the copy in labels-1.pdf p. 2 stays",
    "580000000000000103 · labels-2.pdf p. 1 · the copy in labels-1.pdf p. 6 stays",
  ]);
  assert.deepEqual(leftOutLines([{ ...repeats[2], kept: null, picked: true }], names), [
    "580000000000000104 · labels-1.pdf p. 7 · every copy left out",
    "580000000000000104 · labels-2.pdf p. 2 · every copy left out",
  ]);
  const saved = { batch: 1, courier: "J&T Express", tracking_id: "JY0000001234" };
  const kept = order("580000000000000105", [[0, 1, 3]], null, { difference: "courier", picked: true, saved });
  assert.deepEqual(leftOutLines([kept], names), ["580000000000000105 · labels-1.pdf p. 3 · batch 1's copy stays"]);
  assert.deepEqual(leftOutLines([{ ...kept, kept: 0 }], names), [], "saved again: no copy left out");
});

test("the orders found on the dates before are one row each: the same on every date first, then newest, then by ID", () => {
  const found = (order, day, batch, difference = null) => ({ order_id: `5800000000000001${order}`, day, batch, difference });
  const earlier = [
    found("10", "2026-12-14", 1, "tracking_id"),
    found("09", "2026-12-14", 1, "courier"),
    found("09", "2026-12-14", 2, "courier"),
    found("08", "2026-12-09", 1, "tracking_id"),
    found("07", "2026-12-12", 2),
    found("07", "2026-12-14", 1, "page_count"),
    found("07", "2026-12-10", 1),
    found("11", "2026-11-30", 1),
    found("11", "2026-12-01", 1),
    found("12", "2026-12-12", 1, "tracking_id"),
    found("12", "2026-12-13", 1, "tracking_id"),
  ];
  const rows = earlierOrders(earlier).map((order) => [order.order_id.slice(-2), order.same, order.saved, order.differs]);
  assert.deepEqual(rows, [
    ["11", true, "2 dates, Mon 30 Nov to Tue 1 Dec", "Same label"],
    ["07", false, "3 dates, Thu 10 to Mon 14 Dec", "Page count on Mon 14"],
    ["09", false, "Mon, 14 Dec, batches 1 and 2", "Courier"],
    ["10", false, "Mon, 14 Dec, batch 1", "Tracking ID"],
    ["12", false, "2 dates, Sat 12 to Sun 13 Dec", "Tracking ID on every date"],
    ["08", false, "Wed, 9 Dec, batch 1", "Tracking ID"],
  ], "an order the same on some dates and not on another differs on some date");
  assert.equal(texts.repeats.earlierFound(5), "5 orders saved on the 7 dates before", "orders, not dates");
  assert.equal(texts.repeats.earlierSplit(12, 18), "12 the same on every date · 18 differ on some date");
  assert.equal(texts.repeats.earlierSplit(0, 3), "3 differ on some date");
  assert.equal(texts.repeats.difference("courier"), "Differs: the courier");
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
  assert.deepEqual(
    [texts.repeats.leftOut(14), texts.repeats.leftOut(1, 3), texts.repeats.leftOut(0, 1)],
    ["14 copies left out", "1 copy and 3 pages left out", "1 page left out"],
  );
});
