// The Summary page's state against a faked back end: a choice reads the summary of its dates and
// account, **Cancel** brings back the choice shown, a newer reading wins over an older one, and
// **Save to PDF** saves the summary shown where the owner chooses.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";

const { RangeSummary, RANGE_ORDER } = await import("../src/lib/rangeSummary.svelte.ts");
const { texts } = await import("../src/texts.ts");

const view = (from, to, accounts = ["Toko Alfa", "Toko Beta"]) => ({
  view: { title: "Summary", counts: "", totals: { orders: 3, units: 4, batches: 1, groups: 0 }, parts: [] },
  from,
  to,
  accounts,
});

const asked = (calls) => calls.filter((call) => call.command === "range_summary_view").map((call) => call.args.choice);
const page = (waitFor = (_text, job) => job()) => new RangeSummary(() => "2026-12-07", waitFor);

test("the page opens on the last 7 days; a choice reads its dates with their progress", async () => {
  const seen = [];
  const calls = useBackend({
    range_summary_view: ({ choice, progress }) => {
      progress.onmessage({ done: 1, all: 2 });
      seen.push(summary.progress);
      return choice.range ? view(choice.range.from, choice.range.to) : view("2026-11-20", "2026-12-07");
    },
  });
  const summary = page();
  await summary.load();
  assert.deepEqual(seen, [{ done: 1, all: 2 }], "how far the reading came, while it ran");
  assert.equal(summary.progress, null);
  assert.equal(summary.shown.from, "2026-12-01");
  assert.deepEqual(calls[0].args.order, RANGE_ORDER, "the items most packed first");

  summary.choose("all");
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(summary.range, { from: "2026-11-20", to: "2026-12-07" }, "the boxes show the dates read");
  summary.choose("custom");
  assert.equal(asked(calls).length, 2, "Custom reads nothing until a date is changed");
  summary.setRange({ from: "2026-12-05", to: "2026-12-02" });
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(asked(calls), [
    { range: { from: "2026-12-01", to: "2026-12-07" }, account: null },
    { range: null, account: null },
    { range: { from: "2026-12-02", to: "2026-12-05" }, account: null },
  ]);

  summary.setAccount("Toko Beta");
  summary.sortPicks("item");
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(calls.at(-1).args, {
    choice: { range: { from: "2026-12-02", to: "2026-12-05" }, account: "Toko Beta" },
    order: { ...RANGE_ORDER, picks: { key: "item", direction: "ascending" } },
    progress: calls.at(-1).args.progress,
  });
});

test("Cancel brings back the choice shown; cancelled before anything was read, it says so", async () => {
  let answer = (choice) => view(choice.range.from, choice.range.to);
  const calls = useBackend({
    range_summary_view: ({ choice }) => answer(choice),
    range_summary_cancel: () => undefined,
  });
  const summary = page();
  await summary.load();
  answer = () => null;
  summary.setAccount("Toko Alfa");
  summary.choose("month");
  summary.sortPicks("item");
  await summary.cancel();
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual([summary.preset, summary.account, summary.range], ["week", null, { from: "2026-12-01", to: "2026-12-07" }]);
  assert.deepEqual(summary.order, RANGE_ORDER, "and the sort of the tables shown");
  assert.equal(summary.cancelled, false);
  answer = () => {
    throw new Error("a date cannot be read");
  };
  summary.setAccount("Toko Beta");
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.match(summary.error, /cannot be read/);
  assert.equal(summary.account, null, "a reading that failed gives the choice shown back too");
  answer = () => null;
  assert.ok(calls.some((call) => call.command === "range_summary_cancel"));

  const first = page();
  await first.load();
  assert.deepEqual([first.shown, first.cancelled], [null, true]);
});

test("a newer reading wins; the account chosen stays listed; closing drops the summary", async () => {
  const pending = [];
  const calls = useBackend({
    range_summary_view: ({ choice }) => new Promise((resolve) => pending.push(() => resolve(view(choice.range.from, choice.range.to, ["Toko Beta"])))),
    range_summary_cancel: () => undefined,
    range_summary_close: () => undefined,
  });
  const summary = page();
  const older = summary.load();
  summary.choose("this-month");
  const [first, second] = pending;
  second();
  await new Promise((resolve) => setTimeout(resolve, 0));
  first();
  await older;
  assert.equal(summary.preset, "this-month");
  assert.deepEqual(summary.shown.from, "2026-12-01");
  assert.equal(summary.reading, false);

  summary.account = "Toko Alfa";
  assert.deepEqual(summary.accounts(), ["Toko Alfa", "Toko Beta"]);
  summary.account = null;
  assert.deepEqual(summary.accounts(), ["Toko Beta"]);

  summary.choose("week");
  summary.close();
  assert.deepEqual(
    calls.slice(-2).map((call) => call.command),
    ["range_summary_cancel", "range_summary_close"],
    "a reading under way is stopped",
  );
});

test("Save to PDF saves the summary shown, as sorted, where the owner chooses", async () => {
  let picked = "C:\\Users\\Owner\\Desktop\\summary.pdf";
  const waits = [];
  const calls = useBackend({
    range_summary_view: ({ choice }) => view(choice.range.from, choice.range.to),
    "plugin:dialog|save": () => picked,
    save_range_summary_pdf: () => undefined,
  });
  const summary = page((text, job) => {
    waits.push(text);
    return job();
  });
  await summary.load();
  summary.account = "Toko Alfa";
  await summary.save();
  const options = calls.find((call) => call.command === "plugin:dialog|save").args.options;
  assert.equal(options.defaultPath, "2026-12-01 to 2026-12-07 Stats - Toko Alfa.pdf");
  assert.deepEqual(calls.at(-1), {
    command: "save_range_summary_pdf",
    args: { choice: { range: { from: "2026-12-01", to: "2026-12-07" }, account: "Toko Alfa" }, order: RANGE_ORDER, path: picked },
  });
  assert.deepEqual(waits, [texts.summary.saving]);
  assert.equal(summary.saved, "Saved summary.pdf");

  // Cancel in the dialog saves nothing.
  picked = null;
  calls.length = 0;
  await summary.save();
  assert.equal(calls.some((call) => call.command === "save_range_summary_pdf"), false);
});
