// The repeated orders after a read: the copies that print the same and are left out, the changed
// orders that wait for a pick, the list of the copies left out, the file list's lines, which follow
// each file and hold for the list as it stands after a file is taken off or added, and the orders
// saved on the dates before, one row each.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";
import { formatDayList } from "../src/dates.ts";
const { changed, earlierOrders, fileLines, leftOutRows, same, settled } = await import(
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
    leftOutRows(same(repeats), names),
    [
      { order_id: "580000000000000102", file: "labels-1.pdf", start: 4, end: 5, kept: { file: "labels-1.pdf", page: 2 } },
      { order_id: "580000000000000103", file: "labels-2.pdf", start: 1, end: 1, kept: { file: "labels-1.pdf", page: 6 } },
    ],
    "the changed order is not among them",
  );
  assert.deepEqual(changed(repeats).map((item) => item.order_id), ["580000000000000104"]);
  assert.equal(settled(repeats), false, "the first copy kept is no pick");
  const picked = repeats.map((item) => (item.difference ? { ...item, kept: null, picked: true } : item));
  assert.equal(settled(picked), true, "left out is a pick too");
  assert.equal(settled(repeats.slice(0, 2)), true, "nothing changed, nothing to pick");
});

test("the table of copies left out names the copy kept, a saved batch's, or none", () => {
  const kept = (rows) => rows.map((row) => row.kept);
  assert.deepEqual(kept(leftOutRows([{ ...repeats[2], kept: null, picked: true }], names)), [null, null]);
  const kept0 = { batch: 1, courier: "J&T Express", tracking_id: "JY0000001234" };
  const savedKept = order("580000000000000105", [[0, 1, 3]], null, { difference: "courier", picked: true, saved: kept0 });
  assert.deepEqual(kept(leftOutRows([savedKept], names)), [{ batch: 1 }]);
  assert.deepEqual(leftOutRows([{ ...savedKept, kept: 0 }], names), [], "saved again: no copy left out");
  assert.deepEqual(
    [texts.repeats.pages(4, 5), texts.repeats.pages(3, 3), texts.repeats.keptBatch(1), texts.repeats.keptNone],
    ["p. 4–5", "p. 3", "batch 1's copy", "none"],
  );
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
  const rows = earlierOrders(earlier).map((order) => [order.order_id.slice(-2), order.same, order.saved, order.label]);
  assert.deepEqual(rows, [
    ["11", true, "Mon 30 Nov, Tue 1 Dec", "Same"],
    ["07", false, "Thu 10, Sat 12, Mon 14 Dec", "Page count differs on Mon 14 Dec"],
    ["09", false, "Mon 14 Dec", "Courier differs"],
    ["10", false, "Mon 14 Dec", "Tracking ID differs"],
    ["12", false, "Sat 12, Sun 13 Dec", "Tracking ID differs on every date"],
    ["08", false, "Wed 9 Dec", "Tracking ID differs"],
  ], "an order the same on some dates and not on another differs on some date; no batch on any row");
  assert.deepEqual(
    [
      formatDayList(["2026-12-15", "2026-12-12", "2026-12-16"]),
      formatDayList(["2026-12-11", "2026-12-12", "2026-12-13", "2026-12-14", "2026-12-15", "2026-12-16", "2026-12-17"]),
      formatDayList(["2026-11-29", "2026-11-30", "2026-12-01", "2026-12-03"]),
    ],
    ["Sat 12, Tue 15, Wed 16 Dec", "Fri 11 to Thu 17 Dec", "Sun 29 Nov to Tue 1 Dec, Thu 3 Dec"],
    "a run only for three or more days that follow on",
  );
  assert.equal(texts.repeats.earlierEach("Fri 11 to Thu 17 Dec"), "each on Fri 11 to Thu 17 Dec");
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
