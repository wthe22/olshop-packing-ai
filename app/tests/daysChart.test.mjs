// The orders-per-day chart's scales: the span's dates in columns of a date, a week or a month, the
// round steps of its axis, which columns carry a date, and the busiest column.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { busiest, columns, daysIn, labelEvery, mondayOf, niceTicks, stepFor } = await import("../src/lib/daysChart.ts");

const day = (date, orders, units = orders, batches = 1) => ({ date, orders, units, batches });
const counts = (list) => list.map((column) => [column.date, column.last, column.orders]);

test("the dates of a span, and the Monday of a date's week", () => {
  assert.equal(daysIn("2026-12-01", "2026-12-07"), 7);
  assert.equal(daysIn("2026-11-28", "2026-12-03"), 6);
  assert.equal(daysIn("2026-12-07", "2026-12-07"), 1);
  assert.equal(mondayOf("2026-12-07"), "2026-12-07", "a Monday is its own");
  assert.equal(mondayOf("2026-12-06"), "2026-11-30", "a Sunday ends the week before");
  assert.equal(mondayOf("2027-01-01"), "2026-12-28");
});

test("a column holds a date while the dates fit the width, else a week, else a month", () => {
  assert.equal(stepFor("2026-12-01", "2026-12-07", 400), "day");
  assert.equal(stepFor("2026-01-01", "2026-04-10", 400), "day", "100 dates in 100 columns");
  assert.equal(stepFor("2026-01-01", "2026-12-31", 400), "week");
  assert.equal(stepFor("2021-01-01", "2026-12-31", 400), "month");
});

test("each date's counts go into its column; a column without an order counts 0", () => {
  const rows = [day("2026-12-01", 2), day("2026-12-05", 3), day("2026-12-14", 4)];
  assert.deepEqual(counts(columns("2026-12-01", "2026-12-03", rows, "day")), [
    ["2026-12-01", "2026-12-01", 2],
    ["2026-12-02", "2026-12-02", 0],
    ["2026-12-03", "2026-12-03", 0],
  ]);
  assert.deepEqual(counts(columns("2026-12-01", "2026-12-14", rows, "week")), [
    ["2026-12-01", "2026-12-06", 5],
    ["2026-12-07", "2026-12-13", 0],
    ["2026-12-14", "2026-12-14", 4],
  ]);
  const months = columns("2026-11-15", "2027-01-02", [day("2026-12-31", 9, 12, 2)], "month");
  assert.deepEqual(counts(months), [
    ["2026-11-15", "2026-11-30", 0],
    ["2026-12-01", "2026-12-31", 9],
    ["2027-01-01", "2027-01-02", 0],
  ]);
  assert.deepEqual([months[1].units, months[1].batches], [12, 2]);
});

test("the axis rises in round steps to the busiest count", () => {
  const cases = [
    [0, [0, 1]],
    [1, [0, 1]],
    [7, [0, 2, 4, 6, 8]],
    [100, [0, 25, 50, 75, 100]],
    [301, [0, 100, 200, 300, 400]],
    [1850, [0, 500, 1000, 1500, 2000]],
  ];
  for (const [max, want] of cases) assert.deepEqual(niceTicks(max), want, `up to ${max}`);
});

test("dates are labelled every few columns so that they fit, and the busiest column is found", () => {
  assert.equal(labelEvery(7, 600, 52), 1);
  assert.equal(labelEvery(30, 600, 52), 3);
  assert.equal(labelEvery(365, 104, 52), 183);
  const list = (orders) => orders.map((n, i) => ({ date: `2026-12-0${i + 1}`, last: "", orders: n, units: n, batches: 1 }));
  assert.equal(busiest(list([0, 5, 5, 2])), 1, "the first of the busiest");
  assert.equal(busiest(list([0, 0])), null);
});
