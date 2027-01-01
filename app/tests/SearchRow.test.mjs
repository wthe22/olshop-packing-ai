// @vitest-environment jsdom
// A Search card's **Open**: it names the order's group PDF and asks for it; an order of an archived
// date says *PDF deleted* in its place. No back end is called.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

const { default: SearchRow } = await import("../src/lib/SearchRow.svelte");
const { texts } = await import("../src/texts.ts");

const row = {
  day: "2026-10-07",
  order_id: "580000000000000042",
  other_order_ids: [],
  tracking_id: "JY0000001234",
  courier: "jnt",
  shop: "Toko Contoh",
  account: "toko_contoh",
  items: [{ name: "Sepatu", variant: "", quantity: 2, sku: null }],
  total_quantity: 2,
  batch: 1,
  batch_time: "09:15",
  group: "1-A",
  group_name: "Sepatu",
  file: "1-A Sepatu x2.pdf",
  first_page: 3,
  last_page: 3,
  input: "labels_1.pdf",
  input_hash: "3f1c0a9be2d4",
  input_first_page: 7,
  input_last_page: 7,
  archived: false,
  saved_again: null,
  opens_input: false,
  stored_input: "1 Input 01 3f1c0a9be2d4.pdf",
};

function card(shown) {
  const opened = [];
  const noop = () => {};
  render(SearchRow, {
    row: shown,
    traced: false,
    onTrace: noop,
    onClickText: noop,
    onOpenOutput: (file, page) => opened.push([file, page]),
  });
  return opened;
}

test("Open names the order's group PDF and asks for it", async () => {
  const opened = card(row);
  const open = screen.getByRole("button", { name: texts.search.open });
  assert.equal(open.getAttribute("title"), null);
  await fireEvent.click(open);
  assert.deepEqual(opened, [["1-A Sepatu x2.pdf", row.first_page]]);
});

test("Open shows the order's label PDF at its page when its group PDF was removed", async () => {
  const opened = card({ ...row, opens_input: true });
  const open = screen.getByRole("button", { name: texts.search.open });
  assert.equal(open.getAttribute("title"), texts.search.openInput);
  await fireEvent.click(open);
  assert.deepEqual(opened, [["1 Input 01 3f1c0a9be2d4.pdf", 7]]);
});

test("an order of an archived date says PDF deleted in Open's place, its reason in the tooltip", () => {
  card({ ...row, archived: true });
  assert.equal(screen.queryByRole("button", { name: texts.search.open }), null);
  assert.equal(screen.getByText(texts.day.deleted).title, texts.archive.archivedRow);
});

test("a label for two orders shows both Order IDs, the main one first", () => {
  card({ ...row, other_order_ids: ["580000000000000041"] });
  const ids = screen.getAllByText(/^5800000000000000\d\d$/).map((id) => id.textContent);
  assert.deepEqual(ids, ["580000000000000042", "580000000000000041"]);
});

test("the older copy of an order saved again is marked", () => {
  card({ ...row, saved_again: 2 });
  assert.ok(screen.getByText(texts.search.savedAgain(2)));
});
