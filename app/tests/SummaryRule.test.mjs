// @vitest-environment jsdom
// A batch summary's sort rule drawn from made-up parts: the rule's label order under its head, each
// group with its filter and its own label order, and the words of a group with neither. No back end
// is called.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { render, screen, within } from "@testing-library/svelte";

const { default: SummaryParts } = await import("../src/lib/SummaryParts.svelte");
const { texts } = await import("../src/texts.ts");
const { PDF_ORDER } = await import("../src/lib/api/summary.ts");

const words = texts.summary;
const rule = {
  kind: "rule",
  heading: "Sort rule · harian",
  label_order: "Labels: Ship by Earliest first",
  groups: [
    {
      code: "A",
      name: "Sepatu",
      filter: 'name contains "sepatu"',
      label_order: "Total quantity High to low, then by Product name A to Z",
    },
    { code: "PAGI-SEKALI", name: "Lainnya", filter: null, label_order: null },
  ],
};
const versions = {
  kind: "facts",
  heading: "Versions",
  right: null,
  rows: [{ key: null, text: "schema 1.0 · Packing v0.9.0", bold: false, counts: [null, null] }],
};

test("the sort rule says its label order, then each group's filter and label order", () => {
  render(SummaryParts, {
    props: { parts: [rule, versions], order: PDF_ORDER, onSortPicks: () => {}, onSortContents: () => {} },
  });
  const card = screen.getByText("Sort rule · harian").closest("section");
  assert.ok(within(card).getByText("Labels: Ship by Earliest first"));
  const heads = within(card)
    .getAllByRole("columnheader")
    .map((head) => head.textContent);
  assert.deepEqual(heads, [words.columns.group, words.columns.filter, words.columns.labelOrder]);
  const rows = within(card)
    .getAllByRole("row")
    .slice(1)
    .map((row) => [...row.querySelectorAll("td")].map((cell) => cell.textContent));
  assert.deepEqual(rows, [
    ["A", "Sepatu", 'name contains "sepatu"', "Total quantity High to low, then by Product name A to Z"],
    ["PAGI-SEKALI", "Lainnya", words.everyOrderLeft, words.asRule],
  ]);
});

test("a row without a key starts its text at the left; without counts it runs to the right", () => {
  const counted = {
    key: "1-A",
    text: "Sepatu",
    bold: false,
    counts: [{ n: 1, one: "order", many: "orders" }, null],
  };
  const batch = { kind: "facts", heading: "Batch 1", right: null, rows: [counted] };
  render(SummaryParts, {
    props: { parts: [versions, batch], order: PDF_ORDER, onSortPicks: () => {}, onSortContents: () => {} },
  });
  const text = screen.getByText("schema 1.0 · Packing v0.9.0");
  assert.equal(text.previousElementSibling, null);
  assert.equal(text.nextElementSibling, null);
  assert.equal(text.style.gridColumn, "1 / -1");
  const keyed = screen.getByText("Sepatu");
  assert.equal(keyed.previousElementSibling.textContent, "1-A");
  assert.equal(keyed.style.gridColumn, "2 / 3");
  assert.equal(keyed.nextElementSibling.textContent, "1 order");
});
