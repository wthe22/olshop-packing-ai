// @vitest-environment jsdom
// A Search card's **Open**: it names the input PDF the order was read from and asks for it; an order
// of an archived date, or one whose batch lists no input, has none. No back end is called.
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
  input_file: "1 Input 01 3f1c0a9be2d4.pdf",
  input_first_page: 7,
  input_last_page: 7,
  reprints: [],
  archived: false,
};

function card(shown) {
  const opened = [];
  const noop = () => {};
  render(SearchRow, {
    row: shown,
    ticked: false,
    traced: false,
    onToggle: noop,
    onTrace: noop,
    onClickText: noop,
    onOpenInput: () => opened.push(shown.order_id),
  });
  return opened;
}

test("Open names the input PDF the order was read from and asks for it", async () => {
  const opened = card(row);
  const open = screen.getByRole("button", { name: texts.search.open });
  assert.equal(open.getAttribute("title"), texts.search.openFile("labels_1.pdf"));
  await fireEvent.click(open);
  assert.deepEqual(opened, ["580000000000000042"]);
});

test("an order of an archived date, or one whose batch lists no input, has no Open", () => {
  card({ ...row, archived: true });
  card({ ...row, order_id: "580000000000000057", input_file: "" });
  assert.equal(screen.queryByRole("button", { name: texts.search.open }), null);
});
