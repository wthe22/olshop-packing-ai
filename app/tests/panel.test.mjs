// The panel's months: newest first, and only the open date's month and the current month start
// open; which rows offer **Archive**.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { daysFrom, formatMonth, formatShortDay } from "../src/dates.ts";
const { aroundToday, months } = await import("../src/lib/panel.ts");
const { texts } = await import("../src/texts.ts");

const row = (date) => ({ date, today: false, orders: 1, damaged: false, folder: null, archived: false });

test("the dates fold by month, the open and the current month open", () => {
  const dates = ["2026-11-02", "2026-10-21", "2026-10-20", "2026-09-30", "2026-08-01"].map(row);
  const list = months(dates, "2026-09-30", "2026-11-02");
  assert.deepEqual(
    list.map((month) => [month.key, month.rows.length, month.startsOpen]),
    [
      ["2026-11", 1, true],
      ["2026-10", 2, false],
      ["2026-09", 1, true],
      ["2026-08", 1, false],
    ],
  );
  assert.deepEqual(months([], "2026-10-07", "2026-10-07"), []);
  assert.deepEqual([formatMonth("2026-10"), formatShortDay("2026-10-21")], ["October 2026", "Wed, 21 Oct"]);
});

test("today stands apart from the days before, with any date after it", () => {
  const dates = ["2026-11-03", "2026-11-02", "2026-11-01", "2026-10-31"].map(row);
  const { now, past } = aroundToday(dates, "2026-11-02");
  assert.deepEqual([now, past].map((rows) => rows.map(({ date }) => date)), [
    ["2026-11-03", "2026-11-02"],
    ["2026-11-01", "2026-10-31"],
  ]);
});

test("a date is said by how far from today it is", () => {
  const said = (day) => texts.day.fromToday(daysFrom("2026-11-02", day));
  assert.deepEqual(["2026-11-02", "2026-11-01", "2026-10-31", "2025-11-02", "2026-11-03", "2026-11-04"].map(said), [
    "today",
    "yesterday",
    "2 days ago",
    "365 days ago",
    "tomorrow",
    "in 2 days",
  ]);
});
