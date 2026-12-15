// The Summary screen's sorting and **Save to PDF**, with a faked back end: the order each head
// click gives, the name the save dialog offers, and what is saved where.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { texts } from "../src/texts.ts";
import { PDF_ORDER, nextSort } from "../src/lib/api/summary.ts";

test("a head click sorts by its column; a second click turns the order around", () => {
  const table = [
    [PDF_ORDER.picks, "units", { key: "units", direction: "descending" }],
    [PDF_ORDER.picks, "item", { key: "item", direction: "descending" }],
    [{ key: "units", direction: "descending" }, "units", { key: "units", direction: "ascending" }],
    [PDF_ORDER.contents, "items", { key: "items", direction: "ascending" }],
    [PDF_ORDER.contents, "orders", { key: "orders", direction: "descending" }],
    [{ key: "orders", direction: "descending" }, "number", { key: "number", direction: "ascending" }],
  ];
  for (const [sort, key, want] of table) {
    assert.deepEqual(nextSort(sort, key, ["units", "orders"]), want, `${sort.key} then ${key}`);
  }
});

test("the save dialog offers a name of the date, the batch and the account", () => {
  assert.equal(texts.summary.fileName("2026-10-07", null, null), "2026-10-07 Day Summary.pdf");
  assert.equal(texts.summary.fileName("2026-10-07", 2, "Toko Alfa"), "2026-10-07 Batch 2 Summary - Toko Alfa.pdf");
  assert.equal(
    texts.summary.ledger({ read: 8, written: 5, repeats: 3, earlier: 0, unread: 0 }),
    "8 pages read · 5 written · 3 left out (3 repeats, 0 saved earlier)",
  );
  assert.equal(
    texts.summary.ledger({ read: 9, written: 5, repeats: 3, earlier: 0, unread: 1 }),
    "9 pages read · 5 written · 4 left out (3 repeats, 0 saved earlier, 1 not read)",
  );
});

test("Save to PDF saves where the owner chooses, once; Cancel and a finding keep nothing", async () => {
  let picked = "C:\Users\Owner\Desktop\summary.pdf";
  let finish;
  const calls = useBackend({
    ...backend(),
    "plugin:dialog|save": () => picked,
    save_summary_pdf: () => new Promise((resolve) => (finish = resolve)),
  });
  const shell = new Shell();
  shell.day = "2026-10-07";
  shell.openSummary(2);
  const order = { ...PDF_ORDER, picks: { key: "units", direction: "descending" } };

  // A second click while it is saved starts nothing; its dialog shows after a moment.
  const first = shell.saveSummary("Toko Alfa", order);
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.equal(await shell.saveSummary("Toko Alfa", order), null);
  assert.equal(calls.filter((call) => call.command === "save_summary_pdf").length, 1, "saved once");
  await new Promise((resolve) => setTimeout(resolve, 250));
  assert.equal(shell.working, texts.summary.saving);
  finish([]);
  assert.equal(await first, picked);
  assert.equal(shell.working, null);
  const asked = calls.find((call) => call.command === "plugin:dialog|save").args.options;
  assert.equal(asked.defaultPath, "2026-10-07 Batch 2 Summary - Toko Alfa.pdf");
  assert.deepEqual(calls.find((call) => call.command === "save_summary_pdf").args, {
    day: "2026-10-07",
    summary: { batch: 2, account: "Toko Alfa", order },
    path: picked,
  });

  // A finding of the check keeps nothing and is shown.
  calls.length = 0;
  const second = shell.saveSummary(null, PDF_ORDER);
  await new Promise((resolve) => setTimeout(resolve, 10));
  finish(["page 3 of labels_1.pdf is in no output."]);
  assert.equal(await second, null);
  assert.equal(shell.error, "page 3 of labels_1.pdf is in no output.");

  // Cancel in the dialog saves nothing.
  calls.length = 0;
  picked = null;
  shell.openSummary(null);
  assert.equal(await shell.saveSummary(null, PDF_ORDER), null);
  assert.equal(calls.some((call) => call.command === "save_summary_pdf"), false);
});

test("Day summary and a batch's Summary open the screen; its read asks for the order shown", async () => {
  const { summaryView } = await import("../src/lib/api/summary.ts");
  const calls = useBackend({
    ...backend(),
    summary_view: () => ({ title: "Day summary · All accounts · 2026-10-07", counts: "7 orders", parts: [] }),
  });
  const shell = new Shell();
  shell.openSummary(null);
  assert.equal(shell.screen, "summary");
  assert.equal(shell.summaryBatch, null);
  shell.openSummary(2);
  assert.equal(shell.summaryBatch, 2);

  const view = await summaryView("2026-10-07", 2, "Toko Alfa", PDF_ORDER);
  assert.equal(view.counts, "7 orders");
  assert.deepEqual(calls.at(-1), {
    command: "summary_view",
    args: { day: "2026-10-07", summary: { batch: 2, account: "Toko Alfa", order: PDF_ORDER } },
  });
});
