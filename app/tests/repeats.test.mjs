// The repeated orders after a read: the copies that print the same and are left out, the changed
// orders that wait for a pick, the list of the copies left out, and the orders saved on the dates
// before, one row each.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";
import { formatDayList } from "../src/dates.ts";
const { changed, earlierOrders, leftAsRepeats, leftOutRows } = await import(
  "../src/lib/repeats.ts"
);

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

test("the table lists every copy the warning counts; a changed order waits for its pick", () => {
  assert.deepEqual(
    leftOutRows(leftAsRepeats(repeats), names),
    [
      { order_id: "580000000000000102", file: "labels-1.pdf", start: 4, end: 5, kept: { file: "labels-1.pdf", page: 2 }, gone: false },
      { order_id: "580000000000000103", file: "labels-2.pdf", start: 1, end: 1, kept: { file: "labels-1.pdf", page: 6 }, gone: false },
      { order_id: "580000000000000104", file: "labels-2.pdf", start: 2, end: 2, kept: { file: "labels-1.pdf", page: 7 }, gone: false },
    ],
    "the changed order with its first copy kept, as it is saved if ignored",
  );
  assert.deepEqual(
    leftOutRows(leftAsRepeats(repeats), names, [1]).map((row) => row.gone),
    [false, true, true],
    "file 2 taken off: its copies crossed out",
  );
  assert.deepEqual(changed(repeats).map((item) => item.order_id), ["580000000000000104"]);
  const saved = { batch: 1, courier: "J&T Express", tracking_id: "JY0000001234" };
  const keepsSaved = order("580000000000000105", [[0, 1, 3]], null, { difference: "courier", picked: true, saved });
  const leftOut = order("580000000000000106", [[1, 1, 4], [2, 2, 3]], null, { difference: "courier", picked: true });
  assert.deepEqual(
    leftAsRepeats([keepsSaved, leftOut]).map((item) => item.order_id),
    ["580000000000000106"],
    "an order keeping its earlier batch's copy counts as saved earlier; one left out is a repeat",
  );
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
  const found = (order, day, batch, difference = null) => ({
    order_id: `5800000000000001${order}`,
    day,
    batch,
    difference,
    file: order < "10" ? { path: "C:/labels/10.pdf", name: "10.pdf" } : { path: "C:/labels/9.pdf", name: "9.pdf" },
    page_start: 20 - Number(order),
    page_end: 20 - Number(order),
  });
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
  const rows = earlierOrders(earlier).map((order) => [order.order_id.slice(-2), order.same, order.file.name, order.pages, order.saved, order.label]);
  assert.deepEqual(rows, [
    ["11", true, "9.pdf", "p. 9", "Mon 30 Nov, Tue 1 Dec", "Same"],
    ["12", false, "9.pdf", "p. 8", "Sat 12, Sun 13 Dec", "Tracking ID differs on every date"],
    ["10", false, "9.pdf", "p. 10", "Mon 14 Dec", "Tracking ID differs"],
    ["09", false, "10.pdf", "p. 11", "Mon 14 Dec", "Courier differs"],
    ["08", false, "10.pdf", "p. 12", "Wed 9 Dec", "Tracking ID differs"],
    ["07", false, "10.pdf", "p. 13", "Thu 10, Sat 12, Mon 14 Dec", "Page count differs on Mon 14 Dec"],
  ], "an order the same on some dates and not on another differs on some date; a file at a time, page by page; no batch on any row");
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
  assert.equal(texts.repeats.earlierAllSame(12), "12 the same on every date");
  assert.equal(texts.repeats.earlierSomeDiffer(3), "3 differ on some date");
  assert.equal(texts.repeats.difference("courier"), "Differs: the courier");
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
