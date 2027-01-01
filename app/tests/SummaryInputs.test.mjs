// @vitest-environment jsdom
// A summary's Inputs table drawn: each file with the shops of its orders, its orders, those combined
// into another's label, its pages, pages left out and its short hash; under a file that has any, a line of how many errors and warnings name
// it, no column of its own, that opens its errors and then its warnings under it; each batch's totals
// on its line on the day summary, with how many errors and warnings after its name, and the totals in
// the last row.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

const { default: SummaryInputs } = await import("../src/lib/SummaryInputs.svelte");
const { texts } = await import("../src/texts.ts");

const words = texts.summary;
// jsdom measures nothing: the heads are 0 pixels high there.
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
const ledger = { read: 130, written: 129, repeats: 1, earlier: 0, unread: 0 };
// A file with nothing combined or left out and nothing that names it: an order a page.
const file = (name, pages, hash, shops) => ({
  name,
  pages,
  hash,
  shops,
  orders: pages,
  labels: pages,
  left_out: 0,
  warnings: [],
  errors: [],
});
// Each row's cells as read on a wide card: a file's cell by its name, without the shops it shows
// under the name on a narrow one.
const cells = () =>
  screen
    .getAllByRole("row")
    .map((row) =>
      [...row.querySelectorAll("td")].map((cell) =>
        (cell.querySelector(".name") ?? cell).textContent.replace(/\s+/g, " ").trim(),
      ),
    );
const lines = () => screen.getAllByRole("row").map((row) => row.textContent.replace(/\s+/g, " ").trim());

test("each input names its shops beside its file, its orders, those combined and its pages left out", () => {
  render(SummaryInputs, {
    heading: "Inputs",
    batches: [
      {
        batch: null,
        files: [
          {
            ...file("labels_3.pdf", 130, "3f1c0a9be2d4", ["Toko Alfa"]),
            orders: 120,
            labels: 119,
            left_out: 1,
          },
          file("mixed.pdf", 12, "aaaaaaaaaaaa", ["Toko Alfa", "Toko Beta"]),
          { ...file("no sender.pdf", 2, "bbbbbbbbbbbb", []), orders: 0, labels: 0, left_out: 2 },
        ],
        ledger,
      },
    ],
  });
  const heads = screen.getAllByRole("columnheader").map((head) => head.textContent);
  const c = words.columns;
  assert.deepEqual(heads, [c.file, c.shops, c.orders, c.combined, c.pages, c.leftOut, c.hash], "no column for what is rare");
  const rows = cells();
  assert.deepEqual(rows[1], ["labels_3.pdf", "Toko Alfa", "120", "1", "130", "1", "3f1c0a9be2d4"]);
  assert.deepEqual(rows[2], ["mixed.pdf", "Toko Alfa, Toko Beta", "12", "0", "12", "0", "aaaaaaaaaaaa"]);
  assert.deepEqual(rows[3], ["no sender.pdf", "", "0", "0", "2", "2", "bbbbbbbbbbbb"]);
  assert.deepEqual(rows[4], [c.total, "", "132", "1", "144", "3", ""], "the totals");
  const faint = [...document.querySelectorAll("td.num.none")].map((cell) => cell.closest("tr").querySelector(".name").textContent);
  assert.deepEqual(faint, ["mixed.pdf", "mixed.pdf", "no sender.pdf"], "none combined or left out is faint; no orders, the gap looked for, is not");
  const under = [...document.querySelectorAll(".under-name")].map((shops) => shops.textContent);
  assert.deepEqual(under, ["Toko Alfa", "Toko Alfa, Toko Beta"], "the shops under the name for a narrow card; none for none");
});

test("on the day summary each batch's files stand under its own line", () => {
  render(SummaryInputs, {
    heading: "Inputs",
    batches: [
      {
        batch: 2,
        files: [{ ...file("b.pdf", 3, "cccccccccccc", ["Toko Beta"]), orders: 2, labels: 2, left_out: 1 }],
        ledger,
      },
      { batch: 1, files: [file("a.pdf", 4, "dddddddddddd", ["Toko Alfa"])], ledger },
    ],
  });
  const rows = cells();
  assert.deepEqual(rows[1], [words.inputsOf(2, 1), "", "2", "0", "3", "1", ""], "a batch's line carries its totals");
  assert.deepEqual(rows[3], [words.inputsOf(1, 1), "", "4", "0", "4", "0", ""]);
  assert.deepEqual(rows[5], [words.columns.total, "", "6", "0", "7", "1", ""], "the day's totals last");
});

test("a day batch's line says after its name how many errors and warnings its files have, only when any", () => {
  render(SummaryInputs, {
    heading: "Inputs",
    batches: [
      {
        batch: 2,
        files: [
          { ...file("b.pdf", 3, "cccccccccccc", []), warnings: ["Courier unknown for JY0000001234."] },
          { ...file("c.pdf", 2, "eeeeeeeeeeee", []), errors: ["A page is in two copies."], warnings: ["Slip total differs."] },
        ],
        ledger,
      },
      { batch: 1, files: [file("a.pdf", 4, "dddddddddddd", [])], ledger },
    ],
  });
  const rows = cells();
  assert.equal(rows[1][0], `${words.inputsOf(2, 2)} · 1 error · 2 warnings`, "the batch's own, summed");
  assert.equal(rows[4][0], words.inputsOf(1, 1), "nothing for none");
});

test("under a file, how many errors and warnings name it; closed at first, that line opens them, errors first", async () => {
  render(SummaryInputs, {
    heading: "Inputs",
    batches: [
      {
        batch: null,
        files: [
          {
            ...file("labels_3.pdf", 130, "3f1c0a9be2d4", ["Toko Alfa"]),
            warnings: ["Courier unknown for JY0000001234.", "Courier unknown for JY0000001235."],
            errors: ["A page is in two copies."],
          },
          file("clean.pdf", 2, "bbbbbbbbbbbb", []),
        ],
        ledger,
      },
    ],
  });
  const found = [...document.querySelectorAll(".found")].map((line) => line.closest("tr").querySelector(".name").textContent);
  assert.deepEqual(found, ["labels_3.pdf"], "under the file that has any, none under the others");
  assert.equal(document.querySelector(".found").textContent.trim(), "1 error · 2 warnings", "how many, errors first");
  assert.equal(document.querySelector("tr.total").textContent.includes("error"), false, "not in the totals");
  assert.equal(screen.queryByText("A page is in two copies."), null, "closed at first");
  const count = screen.getByRole("button", { name: "1 error · 2 warnings" });
  assert.equal(count.getAttribute("aria-expanded"), "false");
  await fireEvent.click(count);
  assert.equal(count.getAttribute("aria-expanded"), "true");
  const open = lines();
  assert.equal(open[2], `${words.finding.error} A page is in two copies.`);
  assert.equal(open[3], `${words.finding.warning} Courier unknown for JY0000001234.`);
  assert.equal(open[4], "Courier unknown for JY0000001235.", "the word once for its kind");
  assert.match(open[5], /^clean\.pdf/);
  await fireEvent.click(count);
  assert.equal(screen.queryByText("A page is in two copies."), null, "and closes them");
});

test("an opened list of more than four has a Hide under its last line too", async () => {
  const warnings = [1, 2, 3, 4, 5].map((n) => `Slip total differs for JY000000000${n}.`);
  render(SummaryInputs, {
    heading: "Inputs",
    batches: [{ batch: null, files: [{ ...file("labels.pdf", 9, "3f1c0a9be2d4", []), warnings }], ledger }],
  });
  await fireEvent.click(screen.getByRole("button", { name: "5 warnings" }));
  const rows = lines();
  assert.ok(rows.indexOf(words.hide) > rows.indexOf(warnings[4]), "after the last line");
  await fireEvent.click(screen.getByRole("button", { name: words.hide }));
  assert.equal(screen.queryByText(warnings[0]), null, "and closes the list");
});

test("a day of one batch has no totals row of its own: the batch's line holds them", () => {
  render(SummaryInputs, {
    heading: "Inputs",
    batches: [{ batch: 1, files: [file("a.pdf", 4, "dddddddddddd", [])], ledger }],
  });
  assert.equal(screen.queryByText(words.columns.total), null);
});
