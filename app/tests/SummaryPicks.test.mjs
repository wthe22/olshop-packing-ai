// @vitest-environment jsdom
// A summary's items: one row a variation, its item's name heading the rows of its variations, or
// one row an item whose variations open under it; and the order contents' items in the same
// columns, the quantity, the name and the variation, under a batch group's label order.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

const { default: SummaryPicks } = await import("../src/lib/SummaryPicks.svelte");
const { default: SummaryContents } = await import("../src/lib/SummaryContents.svelte");
const { named, pickGroups } = await import("../src/lib/summaryPicks.ts");
const { texts } = await import("../src/texts.ts");

const words = texts.summary;
const pick = (units, name, variant = "") => ({ units, name, variant });
const picks = [
  pick(3, "Jok Kulit", "Hitam"),
  pick(5, "Jok Kulit", "Merah"),
  pick(4, "Spion Beat"),
  pick(1, "Spion Beat", "honda"),
  pick(9, "Tas Motor"),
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
  assert.deepEqual(
    picks.map((_, i) => named(picks, i)),
    [true, false, true, false, true],
  );
});

test("one row a variation: the item's name heads its variations, in their own column", async () => {
  const sorted = [];
  render(SummaryPicks, { heading: "Items (units packed)", rows: picks, sort: byItem, onSort: (key) => sorted.push(key) });
  const heads = screen.getAllByRole("columnheader").map((head) => head.textContent.trim());
  assert.deepEqual(heads, [words.columns.units, words.columns.item, words.columns.variant]);
  assert.deepEqual(cells().slice(1), [
    ["3", "Jok Kulit", "Hitam"],
    ["5", "", "Merah"],
    ["4", "Spion Beat", words.noVariant],
    ["1", "", "honda"],
    ["9", "Tas Motor", ""],
  ]);
  await fireEvent.click(screen.getByRole("button", { name: words.columns.units }));
  assert.deepEqual(sorted, ["units"]);

  // One row an item: an item of several variations opens to show them; the choice stays.
  await fireEvent.click(screen.getByRole("radio", { name: words.pickViews.items }));
  assert.deepEqual(cells().slice(1), [
    ["8", "Jok Kulit", words.variants(2)],
    ["5", "Spion Beat", words.variants(2)],
    ["9", "Tas Motor", ""],
  ]);
  const jok = screen.getByRole("button", { name: "Jok Kulit" });
  assert.equal(jok.getAttribute("aria-expanded"), "false");
  assert.equal(jok.title, words.showVariants);
  await fireEvent.click(jok);
  assert.equal(jok.getAttribute("aria-expanded"), "true");
  assert.equal(jok.title, words.hideVariants);
  assert.deepEqual(cells().slice(1, 4), [
    ["8", "Jok Kulit", words.variants(2)],
    ["3", "", "Hitam"],
    ["5", "", "Merah"],
  ]);
  await fireEvent.click(jok);
  assert.equal(cells().length, 4, "closed again");
  await fireEvent.click(screen.getByRole("button", { name: "Spion Beat" }));
  assert.deepEqual(cells().slice(2, 5), [
    ["5", "Spion Beat", words.variants(2)],
    ["4", "", words.noVariant],
    ["1", "", "honda"],
  ]);
});

test("an order content's items: the quantity, the name and the variation apart", () => {
  render(SummaryContents, {
    heading: "Order contents",
    right: "1 content · 2 orders",
    rows: [
      {
        number: "1",
        items: [
          { name: "Spion Beat", variant: "honda", quantity: 2 },
          { name: "Tas Motor", variant: "", quantity: 1 },
        ],
        orders: 2,
      },
    ],
    sort: { key: "number", direction: "ascending" },
    onSort: () => {},
  });
  const lines = [...document.querySelectorAll(".line")].map((line) =>
    [...line.children].map((part) => part.textContent),
  );
  assert.deepEqual(lines, [
    ["×2", "Spion Beat", "honda"],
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
