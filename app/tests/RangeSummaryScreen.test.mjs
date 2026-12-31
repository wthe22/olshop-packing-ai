// @vitest-environment jsdom
// The Summary page drawn against a faked back end: the dates' choices, the span as its title, the
// figures, the accounts and couriers with their parts of the orders, and the orders per day as a
// chart whose columns name their dates and as a table whose dates open the Day screen.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, within } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";

const { default: RangeSummaryScreen } = await import("../src/lib/RangeSummaryScreen.svelte");
const { default: DaysChart } = await import("../src/lib/DaysChart.svelte");
const { texts } = await import("../src/texts.ts");

const words = texts.range;
// jsdom measures nothing: a chart is 0 pixels wide there, and is drawn by its own test below.
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
const count = (n, one, many) => ({ n, one, many });
const row = (text, orders, units) => ({
  key: null,
  text,
  bold: false,
  counts: [count(orders, "order", "orders"), units === undefined ? null : count(units, "unit", "units")],
});

const shown = {
  view: {
    title: "Stats · All accounts · 2026-12-01 to 2026-12-07",
    counts: "30 orders · 45 units · 4 batches",
    totals: { orders: 30, units: 45, batches: 4, groups: 0 },
    parts: [
      {
        kind: "days",
        heading: "Orders per day",
        rows: [
          { date: "2026-12-01", orders: 10, units: 15, batches: 2 },
          { date: "2026-12-07", orders: 20, units: 30, batches: 2 },
        ],
      },
      { kind: "counts", heading: "Accounts", right: null, rows: [row("Toko Alfa", 20, 30), row("Toko Beta", 10, 15)] },
      { kind: "counts", heading: "Couriers", right: null, rows: [row("J&T", 30)] },
      { kind: "picks", heading: "Items", rows: [{ units: 45, name: "Sepatu", variant: "" }] },
    ],
  },
  from: "2026-12-01",
  to: "2026-12-07",
  accounts: ["Toko Alfa", "Toko Beta"],
};

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

test("the page shows the span, the figures, the counts and the orders per day", async () => {
  const opened = [];
  const calls = useBackend({
    range_summary_view: () => shown,
    range_summary_close: () => undefined,
  });
  render(RangeSummaryScreen, {
    today: "2026-12-07",
    writing: false,
    readsLabels: false,
    waitFor: (_text, job) => job(),
    onOpenDate: (day) => opened.push(day),
  });
  await tick();
  await tick();

  const choices = screen.getAllByRole("radio").map((radio) => radio.textContent);
  assert.deepEqual(choices.slice(0, 6), Object.values(words.presets));
  assert.ok(screen.getByRole("heading", { name: "Tue, 1 Dec – Mon, 7 Dec 2026" }));
  const orders = within(screen.getByRole("group", { name: "Orders" }));
  assert.ok(orders.getByText("30") && orders.getByText("in 4 batches"));
  assert.ok(within(screen.getByRole("group", { name: "Average orders per packing day" })).getByText("Highest: 20 on Mon, 7 Dec"));

  const alfa = screen.getByText("Toko Alfa", { selector: "td" }).closest("tr");
  assert.deepEqual(
    [...alfa.querySelectorAll("td")].map((cell) => cell.textContent),
    ["Toko Alfa", "", "67%", "20 orders", "30 units"],
  );
  const courier = screen.getByText("J&T").closest("tr");
  assert.equal(courier.querySelectorAll("td").length, 4, "the couriers count no units");

  await fireEvent.click(screen.getByRole("radio", { name: words.views.table }));
  const heads = screen.getAllByRole("columnheader").map((head) => head.textContent);
  assert.deepEqual(heads.slice(0, 4), Object.values(words.columns));
  await fireEvent.click(screen.getByRole("button", { name: "Mon, 7 Dec 2026" }));
  assert.deepEqual(opened, ["2026-12-07"]);

  await fireEvent.click(screen.getByRole("radio", { name: words.presets.all }));
  await tick();
  assert.deepEqual(calls.filter((call) => call.command === "range_summary_view").at(-1).args.choice, {
    range: null,
    account: null,
  });
});

test("Save to PDF greyed says why: the dates being read, not read, or without an order", async () => {
  const answers = [];
  useBackend({
    range_summary_view: () => new Promise((resolve) => answers.push(resolve)),
    range_summary_close: () => undefined,
  });
  const props = { today: "2026-12-07", writing: false, readsLabels: false, waitFor: (_text, job) => job(), onOpenDate: () => {} };
  const { rerender } = render(RangeSummaryScreen, props);
  await tick();
  const save = screen.getByRole("button", { name: texts.summary.save });
  const said = () => [save.disabled, save.title];
  const answer = async (view) => {
    answers.pop()(view);
    await tick();
    await tick();
  };
  assert.deepEqual(said(), [true, words.saveWaits.reading]);
  await answer(null);
  assert.ok(screen.getByText(words.cancelled));
  assert.deepEqual(said(), [true, words.saveWaits.unread]);
  await fireEvent.click(screen.getByRole("radio", { name: words.presets.week }));
  await answer({ ...shown, view: { ...shown.view, parts: [] } });
  assert.deepEqual(said(), [true, words.saveWaits.none]);
  await fireEvent.click(screen.getByRole("radio", { name: words.presets.all }));
  await answer(shown);
  assert.deepEqual(said(), [false, ""]);
  await rerender({ readsLabels: true });
  assert.deepEqual(said(), [true, texts.summary.saveWaits]);
  await rerender({ readsLabels: false });
  assert.deepEqual(said(), [false, ""], "the read ended");
});

test("the chart draws a column for each date with orders, the busiest one numbered", async () => {
  const opened = [];
  const columns = [
    { date: "2026-12-05", last: "2026-12-05", orders: 4, units: 5, batches: 1 },
    { date: "2026-12-06", last: "2026-12-06", orders: 0, units: 0, batches: 0 },
    { date: "2026-12-07", last: "2026-12-07", orders: 20, units: 30, batches: 2 },
  ];
  const { container } = render(DaysChart, {
    columns,
    step: "day",
    width: 600,
    label: "Orders per day",
    onOpenDate: (day) => opened.push(day),
  });
  assert.equal(container.querySelectorAll("path.column").length, 2);
  assert.equal(container.querySelector("text.most").textContent, "20");
  assert.deepEqual(
    [...container.querySelectorAll("text.date")].map((label) => label.textContent),
    ["5 Dec", "6 Dec", "7 Dec"],
  );

  // The plot starts after the axis numbers (`20`: 28 pixels) and each column takes a third of the rest.
  const hit = container.querySelector("rect.hit");
  const slot = (600 - 28 - 6) / 3;
  await fireEvent.pointerMove(hit, { clientX: 2.5 * slot });
  assert.ok(screen.getByText("Mon, 7 Dec 2026") && screen.getByText(words.dayTip(20, 30, 2)));
  await fireEvent.click(hit);
  assert.deepEqual(opened, ["2026-12-07"]);
  await fireEvent.pointerMove(hit, { clientX: 1.5 * slot });
  assert.ok(screen.getByText(words.dayTip(0, 0, 0)));
  await fireEvent.click(hit);
  assert.deepEqual(opened, ["2026-12-07"], "a date without orders opens nothing");
});

test("a date typed is read on Enter or on leaving its box, one picked in the calendar at once", async () => {
  const calls = useBackend({
    range_summary_view: ({ choice }) => ({ ...shown, from: choice.range.from, to: choice.range.to }),
    range_summary_close: () => undefined,
  });
  render(RangeSummaryScreen, { today: "2026-12-07", writing: false, readsLabels: false, waitFor: (_text, job) => job(), onOpenDate: () => {} });
  await tick();
  await fireEvent.click(screen.getByRole("radio", { name: words.presets.custom }));
  const box = screen.getByLabelText(words.rangeUntil);
  const read = () => calls.filter((call) => call.command === "range_summary_view").map((call) => call.args.choice.range);
  const digit = async (key, value) => {
    await fireEvent.keyDown(box, { key });
    await fireEvent.change(box, { target: { value } });
  };
  const first = { from: "2026-12-01", to: "2026-12-07" };
  await digit("0", "2026-12-01");
  await digit("5", "2026-12-05");
  assert.deepEqual(read(), [first], "nothing while it is typed");
  await fireEvent.keyDown(box, { key: "Enter" });
  await fireEvent.blur(box);
  await tick();
  assert.deepEqual(read(), [first, { ...first, to: "2026-12-05" }], "once");
  await fireEvent.pointerDown(box);
  await fireEvent.change(box, { target: { value: "2026-12-06" } });
  assert.deepEqual(read().at(-1), { ...first, to: "2026-12-06" });
  await fireEvent.keyDown(box, { key: "Delete" });
  await fireEvent.change(box, { target: { value: "" } });
  await fireEvent.blur(box);
  assert.equal(box.value, "2026-12-06", "an empty box shows the date read again");
});
