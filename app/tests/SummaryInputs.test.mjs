// @vitest-environment jsdom
// A summary's Inputs table drawn: each file with the shops of its orders, its pages and its short
// hash, and the ledger under the batch.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { render, screen } from "@testing-library/svelte";

const { default: SummaryInputs } = await import("../src/lib/SummaryInputs.svelte");
const { texts } = await import("../src/texts.ts");

const words = texts.summary;
const ledger = { read: 130, written: 129, repeats: 1, earlier: 0 };

test("each input names its shops beside its file, under the heads File, Shops, Pages and Hash", () => {
  render(SummaryInputs, {
    heading: "Inputs",
    batches: [
      {
        batch: null,
        files: [
          { name: "labels_3.pdf", pages: 130, hash: "3f1c0a9be2d4", shops: ["Toko Alfa"] },
          { name: "mixed.pdf", pages: 12, hash: "aaaaaaaaaaaa", shops: ["Toko Alfa", "Toko Beta"] },
          { name: "no sender.pdf", pages: 2, hash: "bbbbbbbbbbbb", shops: [] },
        ],
        ledger,
      },
    ],
  });
  const heads = screen.getAllByRole("columnheader").map((head) => head.textContent);
  assert.deepEqual(heads, [words.columns.file, words.columns.shops, words.columns.pages, words.columns.hash]);
  const rows = screen.getAllByRole("row").map((row) => [...row.querySelectorAll("td")].map((cell) => cell.textContent));
  assert.deepEqual(rows[1], ["labels_3.pdf", "Toko Alfa", "130", "3f1c0a9be2d4"]);
  assert.deepEqual(rows[2], ["mixed.pdf", "Toko Alfa, Toko Beta", "12", "aaaaaaaaaaaa"]);
  assert.deepEqual(rows[3], ["no sender.pdf", "", "2", "bbbbbbbbbbbb"]);
  assert.ok(screen.getByText(words.ledger(ledger)));
});

test("on the day summary each batch's files stand under its own line", () => {
  render(SummaryInputs, {
    heading: "Inputs",
    batches: [
      { batch: 2, files: [{ name: "b.pdf", pages: 3, hash: "cccccccccccc", shops: ["Toko Beta"] }], ledger },
      { batch: 1, files: [{ name: "a.pdf", pages: 4, hash: "dddddddddddd", shops: ["Toko Alfa"] }], ledger },
    ],
  });
  assert.ok(screen.getByText(words.inputsOf(2, 1)));
  assert.ok(screen.getByText(words.inputsOf(1, 1)));
  assert.ok(screen.getByText("Toko Beta") && screen.getByText("Toko Alfa"));
});
