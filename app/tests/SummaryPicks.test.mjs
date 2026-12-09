// @vitest-environment jsdom
// A summary's items: each item a line of its units and its name, its variations side by side under
// the name, each with its own units; or the items alone, an item's variations opened under it on a
// press. And the order contents' items in their columns, the quantity, the name and the variation,
// under a batch group's label order.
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
const pick = (units, name, variant = "") => ({ units, name, variant });
const picks = [
  pick(3, "Jok Kulit", "Hitam"),
  pick(5, "Jok Kulit", "Merah"),
  pick(2, "Kunci Motor", "Biru"),
  pick(4, "Spion Beat"),
  pick(1, "Spion Beat", "honda"),
  pick(9, "Tas Motor"),
];
const byItem = { key: "item", direction: "ascending" };
// Each item's line as read: its units, its name, its variation's tag or its count of variations,
// and its variations' boxes, the units before each.
const lines = () =>
  [...document.querySelectorAll("li.item")].map((item) =>
    [...item.querySelectorAll(":scope > .units, .label, .disclose, .tag, .aside, .pick")].map((part) =>
      part.classList.contains("pick")
        ? [...part.children].map((child) => child.textContent.trim()).join(" ")
        : part.textContent.trim(),
    ),
  );

test("the items as groups: units over the variations, sorted by name as they come or by units", () => {
  const plain = (groups) => groups.map((group) => [group.name, group.units, group.variants.length]);
  assert.deepEqual(plain(pickGroups(picks, byItem)), [
    ["Jok Kulit", 8, 2],
    ["Kunci Motor", 2, 1],
    ["Spion Beat", 5, 2],
    ["Tas Motor", 9, 1],
  ]);
  assert.deepEqual(plain(pickGroups(picks, { key: "units", direction: "descending" })), [
    ["Tas Motor", 9, 1],
    ["Jok Kulit", 8, 2],
    ["Spion Beat", 5, 2],
    ["Kunci Motor", 2, 1],
  ]);
  assert.deepEqual(
    plain(pickGroups(picks, { key: "units", direction: "ascending" })).map(([name]) => name),
    ["Kunci Motor", "Spion Beat", "Jok Kulit", "Tas Motor"],
  );
});

test("each item a line, its variations under its name; or the items alone, opened on a press", async () => {
  const sorted = [];
  render(SummaryPicks, { heading: "Items (units packed)", rows: picks, sort: byItem, onSort: (key) => sorted.push(key) });
  // An item of one variation says it beside its name; one of none, nothing.
  assert.deepEqual(lines(), [
    ["8", "Jok Kulit", "3 Hitam", "5 Merah"],
    ["2", "Kunci Motor", "Biru"],
    ["5", "Spion Beat", `4 ${words.noVariant}`, "1 honda"],
    ["9", "Tas Motor"],
  ]);
  await fireEvent.click(screen.getByRole("button", { name: words.columns.units }));
  await fireEvent.click(screen.getByRole("button", { name: words.columns.item }));
  assert.deepEqual(sorted, ["units", "item"]);

  // The items alone: an item of several variations opens to show them; the choice stays.
  await fireEvent.click(screen.getByRole("radio", { name: words.pickViews.items }));
  assert.deepEqual(lines(), [
    ["8", "Jok Kulit", words.variants(2)],
    ["2", "Kunci Motor", "Biru"],
    ["5", "Spion Beat", words.variants(2)],
    ["9", "Tas Motor"],
  ]);
  const jok = screen.getByRole("button", { name: "Jok Kulit" });
  assert.equal(jok.getAttribute("aria-expanded"), "false");
  assert.equal(jok.title, words.showVariants);
  await fireEvent.click(jok);
  assert.equal(jok.getAttribute("aria-expanded"), "true");
  assert.equal(jok.title, words.hideVariants);
  assert.deepEqual(lines()[0], ["8", "Jok Kulit", words.variants(2), "3 Hitam", "5 Merah"]);
  await fireEvent.click(jok);
  assert.deepEqual(lines()[0], ["8", "Jok Kulit", words.variants(2)], "closed again");
  await fireEvent.click(screen.getByRole("button", { name: "Spion Beat" }));
  assert.deepEqual(lines()[2], ["5", "Spion Beat", words.variants(2), `4 ${words.noVariant}`, "1 honda"]);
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
