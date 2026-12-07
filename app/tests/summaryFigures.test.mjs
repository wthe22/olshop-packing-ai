// The figures at the top of a summary, the dates each choice of the Summary page stands for, and
// the page's texts: its title, the name the save dialog offers and a column's tooltip.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { batchFigures, dayFigures, rangeFigures } = await import("../src/lib/summaryFigures.ts");
const { SUMMARY_PRESETS, summaryRange } = await import("../src/lib/summaryRange.ts");
const { texts } = await import("../src/texts.ts");

const plain = (figures) => figures.map(({ label, value, note }) => [label, value, note]);

test("a batch's and a date's figures: orders, units an order and group PDFs", () => {
  assert.deepEqual(plain(batchFigures({ orders: 129, units: 141, batches: 1, groups: 2 })), [
    ["Orders", "129", null],
    ["Units", "141", "1.1 units an order"],
    ["Group PDFs", "2", null],
  ]);
  assert.deepEqual(plain(dayFigures({ orders: 1284, units: 2071, batches: 3, groups: 5 })), [
    ["Orders", "1,284", "in 3 batches"],
    ["Units", "2,071", "1.6 units an order"],
    ["Group PDFs", "5", null],
  ]);
});

test("the figures of several dates: the days packed of the span and the busiest date", () => {
  const days = [
    { date: "2026-12-01", orders: 10, units: 15, batches: 2 },
    { date: "2026-12-07", orders: 20, units: 30, batches: 2 },
  ];
  assert.deepEqual(plain(rangeFigures({ orders: 30, units: 45, batches: 4, groups: 0 }, days, 7)), [
    ["Orders", "30", "in 4 batches"],
    ["Units", "45", "1.5 units an order"],
    ["Days packed", "2", "of 7 days"],
    ["Orders a day", "15", "most 20 on Mon, 7 Dec"],
  ]);
  assert.deepEqual(plain(rangeFigures({ orders: 0, units: 0, batches: 0, groups: 0 }, [], 1)), [
    ["Orders", "0", "in 0 batches"],
    ["Units", "0", null],
    ["Days packed", "0", "of 1 day"],
    ["Orders a day", "0", null],
  ]);
  const words = texts.summary;
  assert.deepEqual([0, 0.001, 0.42, 1].map(words.share), ["0%", "<1%", "42%", "100%"]);
});

test("each choice of dates stands for its range, counted from today", () => {
  const shown = { from: "2026-09-01", to: "2026-09-15" };
  const cases = [
    ["week", { from: "2026-12-01", to: "2026-12-07" }],
    ["month", { from: "2026-11-08", to: "2026-12-07" }],
    ["this-month", { from: "2026-12-01", to: "2026-12-07" }],
    ["last-month", { from: "2026-11-01", to: "2026-11-30" }],
    ["all", null],
    ["custom", shown],
  ];
  for (const [preset, want] of cases) assert.deepEqual(summaryRange(preset, "2026-12-07", shown), want, preset);
  assert.deepEqual(SUMMARY_PRESETS, cases.map(([preset]) => preset), "shown in this order, the first the default");
  assert.deepEqual(summaryRange("last-month", "2027-01-15", shown), { from: "2026-12-01", to: "2026-12-31" });
  assert.deepEqual(
    SUMMARY_PRESETS.map((preset) => texts.range.presets[preset]),
    ["Last 7 days", "Last 30 days", "This month", "Last month", "All days", "Custom"],
  );
});

test("the page's title, the name the save dialog offers and a column's tooltip", () => {
  const words = texts.range;
  assert.equal(words.span("2026-12-01", "2026-12-07"), "Tue, 1 Dec – Mon, 7 Dec 2026");
  assert.equal(words.span("2025-12-30", "2026-01-02"), "Tue, 30 Dec 2025 – Fri, 2 Jan 2026");
  assert.equal(words.span("2026-12-07", "2026-12-07"), "Mon, 7 Dec 2026");
  assert.equal(words.fileName("2026-12-01", "2026-12-07", null), "2026-12-01 to 2026-12-07 Summary.pdf");
  assert.equal(
    words.fileName("2026-12-01", "2026-12-07", "Toko Alfa"),
    "2026-12-01 to 2026-12-07 Summary - Toko Alfa.pdf",
  );
  assert.equal(words.dayTip(0, 0, 0), "No orders");
  assert.equal(words.dayTip(1, 1, 1), "1 order · 1 unit · 1 batch");
  assert.equal(words.dayTip(301, 480, 2), "301 orders · 480 units · 2 batches");
  assert.deepEqual([words.dayLabel("2026-12-07"), words.monthLabel("2026-12-01")], ["7 Dec", "Dec 2026"]);
  assert.deepEqual([words.reading(0, 0), words.reading(3, 30)], ["Reading the dates", "Reading the dates: date 3 of 30"]);
  assert.equal(texts.nav.summary, "Summary");
});
