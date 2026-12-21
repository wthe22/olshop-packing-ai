// @vitest-environment jsdom
// A summary's items: one row a variation, each with its item's name, or one row an item whose
// variations open under its name; and the order contents' items in the same columns, the quantity, the
// name, the variation and the Seller SKU, under a batch group's label order; on the Stats page, each
// row's share of all.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

const { default: SummaryPicks } = await import("../src/lib/SummaryPicks.svelte");
const { default: SummaryContents } = await import("../src/lib/SummaryContents.svelte");
const { pickGroups } = await import("../src/lib/summaryPicks.ts");
const { texts } = await import("../src/texts.ts");

const words = texts.summary;
const pick = (units, name, variant = "", sku = null) => ({ units, name, variant, sku });
const picks = [
  pick(3, "Jok Kulit", "Hitam", "JOK-KULIT-H"),
  pick(5, "Jok Kulit", "Merah"),
  pick(4, "Spion Beat"),
  pick(1, "Spion Beat", "honda"),
  pick(9, "Tas Motor", "", "TAS-01"),
];
const byItem = { key: "item", direction: "ascending" };
const cells = () =>
  screen.getAllByRole("row").map((row) => [...row.querySelectorAll("td")].map((cell) => cell.textContent.trim()));

test("the items as groups: units over the variations, sorted by name as they come or by units", () => {
  const plain = (groups) => groups.map((group) => [group.name, group.units, group.variants.length]);
  assert.deepEqual(plain(pickGroups(picks, byItem)), [
    ["Jok Kulit", 8, 2],
    ["Spion Beat", 5, 2],
    ["Tas Motor", 9, 1],
  ]);
  assert.deepEqual(plain(pickGroups(picks, { key: "units", direction: "descending" })), [
    ["Tas Motor", 9, 1],
    ["Jok Kulit", 8, 2],
    ["Spion Beat", 5, 2],
  ]);
  assert.deepEqual(
    plain(pickGroups(picks, { key: "units", direction: "ascending" })).map(([name]) => name),
    ["Spion Beat", "Jok Kulit", "Tas Motor"],
  );
});

test("one row a variation: each row names its item, the variation in a column of its own", async () => {
  const sorted = [];
  render(SummaryPicks, { heading: "Items (units packed)", rows: picks, sort: byItem, onSort: (key) => sorted.push(key) });
  const heads = screen.getAllByRole("columnheader").map((head) => head.textContent.trim());
  assert.deepEqual(heads, [words.columns.units, words.columns.item, words.columns.variant, words.columns.sku]);
  assert.deepEqual(cells().slice(1), [
    ["3", "Jok Kulit", "Hitam", "JOK-KULIT-H"],
    ["5", "Jok Kulit", "Merah", ""],
    ["4", "Spion Beat", words.noVariant, ""],
    ["1", "Spion Beat", "honda", ""],
    ["9", "Tas Motor", "", "TAS-01"],
  ]);
  await fireEvent.click(screen.getByRole("button", { name: words.columns.units }));
  assert.deepEqual(sorted, ["units"]);

  // One row an item: an item of several variations opens to show them under its name, indented in
  // its column; the choice stays.
  await fireEvent.click(screen.getByRole("radio", { name: words.pickViews.items }));
  assert.deepEqual(cells().slice(1), [
    ["8", "Jok Kulit", words.variants(2), ""],
    ["5", "Spion Beat", words.variants(2), ""],
    ["9", "Tas Motor", "", "TAS-01"],
  ]);
  const jok = screen.getByRole("button", { name: "Jok Kulit" });
  assert.equal(jok.getAttribute("aria-expanded"), "false");
  assert.equal(jok.title, words.showVariants);
  await fireEvent.click(jok);
  assert.equal(jok.getAttribute("aria-expanded"), "true");
  assert.equal(jok.title, words.hideVariants);
  assert.deepEqual(cells().slice(1, 4), [
    ["8", "Jok Kulit", words.variants(2), ""],
    ["3", "Hitam", "", "JOK-KULIT-H"],
    ["5", "Merah", "", ""],
  ]);
  await fireEvent.click(jok);
  assert.equal(cells().length, 4, "closed again");
  await fireEvent.click(screen.getByRole("button", { name: "Spion Beat" }));
  assert.deepEqual(cells().slice(2, 5), [
    ["5", "Spion Beat", words.variants(2), ""],
    ["4", words.noVariant, "", ""],
    ["1", "honda", "", ""],
  ]);
});

test("an order content's items: the quantity, the name, the variation and the SKU apart", () => {
  render(SummaryContents, {
    heading: "Order contents",
    right: "1 content · 2 orders",
    rows: [
      {
        number: "1",
        items: [
          { name: "Spion Beat", variant: "honda", quantity: 2, sku: "SPION-BEAT-H" },
          { name: "Tas Motor", variant: "", quantity: 1, sku: null },
        ],
        orders: 2,
      },
    ],
    sort: { key: "number", direction: "ascending" },
    onSort: () => {},
  });
  const lines = [...document.querySelectorAll(".item-line")].map((line) =>
    [...line.children].map((part) => part.textContent.trim()),
  );
  assert.deepEqual(lines, [
    ["", words.columns.item, words.columns.variant, words.columns.sku],
    ["×2", "Spion Beat", "honda", "SPION-BEAT-H"],
    ["×1", "Tas Motor", ""],
  ]);
});

test("a batch's group says the order of its labels under its head; a date's contents say none", () => {
  const contents = (labelOrder) => ({
    heading: "A  Sepatu",
    right: "2 orders · 2 units",
    labelOrder,
    rows: [{ number: "A-1", items: [{ name: "Spion Beat", variant: "", quantity: 1 }], orders: 2 }],
    sort: { key: "number", direction: "ascending" },
    onSort: () => {},
  });
  const { unmount } = render(SummaryContents, contents("Labels: Total quantity High to low"));
  const line = document.querySelector(".label-order");
  assert.equal(line.textContent, "Labels: Total quantity High to low");
  assert.equal(line.nextElementSibling.tagName, "TABLE", "between the head and the rows");
  unmount();

  render(SummaryContents, contents(null));
  assert.equal(document.querySelector(".label-order"), null);
});

test("on the Stats page each row says its share of all: a variation's, an item's and its variations' units, a content's orders", async () => {
  const { unmount } = render(SummaryPicks, { heading: "Items", rows: picks, sort: byItem, onSort: () => {}, shares: true });
  await fireEvent.click(screen.getByRole("radio", { name: words.pickViews.variants }));
  const shares = () => cells().slice(1).map((row) => row.slice(0, 2));
  // 22 units in all.
  assert.deepEqual(shares(), [["3", "13.6%"], ["5", "22.7%"], ["4", "18.2%"], ["1", "4.5%"], ["9", "40.9%"]]);
  await fireEvent.click(screen.getByRole("radio", { name: words.pickViews.items }));
  await fireEvent.click(screen.getByRole("button", { name: "Jok Kulit" }));
  assert.deepEqual(shares(), [["8", "36.4%"], ["3", "13.6%"], ["5", "22.7%"], ["5", "22.7%"], ["9", "40.9%"]]);
  unmount();

  const content = (number, orders) => ({ number, items: [{ name: "Spion Beat", variant: "", quantity: 1 }], orders });
  render(SummaryContents, {
    heading: "Order contents",
    right: "2 contents · 4 orders",
    rows: [content("1", 3), content("2", 1)],
    sort: { key: "number", direction: "ascending" },
    onSort: () => {},
    shares: true,
  });
  assert.deepEqual(cells().slice(1).map((row) => row.slice(2)), [["75.0%", "3"], ["25.0%", "1"]]);
  for (const [n, total, said] of [[1, 16, "6.3%"], [1, 2000, "0.1%"], [1, 2001, "<0.1%"], [0, 0, "0.0%"], [5, 5, "100.0%"]]) {
    assert.equal(words.shareOf(n, total), said, `${n} of ${total}, as the Stats PDF says it`);
  }
});
