// A label order as the screens edit it: said in one line with the words of each field's type, the
// legacy order by its name, a key added with a field not used yet in its first direction, a field
// taken from another key trading places with it, a key moved up or down, and the last key kept.
// The summary's line says an order in the same words, written by the engine: its words are checked
// against the window's here. Pure logic; no window opens and nothing is written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import {
  describe,
  directionsOf,
  isLegacy,
  legacyOrder,
  withChange,
  withKey,
  withMove,
  withoutKey,
} from "../src/lib/labelOrder.ts";
import { sortFields } from "../src/fields.ts";
import { texts } from "../src/texts.ts";

const key = (field, direction = "ascending") => ({ field, direction });

test("an order is said in one line, each direction in its field's words, the legacy order by name", () => {
  const cases = [
    [legacyOrder(), "Legacy order"],
    [[key("content_orders", "descending")], "Orders of the same content High to low"],
    [
      [key("total_quantity", "descending"), key("distinct_items", "descending"), key("name")],
      "Total quantity High to low, then by Different items High to low, then by Product name A to Z",
    ],
    [[key("ship_by", "descending"), key("courier", "descending")], "Ship by Latest first, then by Courier Z to A"],
    [[key("order_content"), key("content_orders", "descending")], "Order content A to Z, then by Orders of the same content High to low"],
  ];
  for (const [keys, want] of cases) assert.equal(describe(keys), want);
});

test("the legacy order is the orders of the same content most first, then the order content", () => {
  assert.deepEqual(legacyOrder(), [key("content_orders", "descending"), key("order_content")]);
  assert.equal(isLegacy(legacyOrder()), true);
  assert.equal(isLegacy([key("content_orders", "descending")]), false);
  assert.equal(isLegacy([key("content_orders"), key("order_content")]), false);
});

test("a number's switch shows high to low first, a text's and a date's A to Z and earliest first", () => {
  assert.deepEqual(directionsOf("total_quantity"), ["descending", "ascending"]);
  assert.deepEqual(directionsOf("order_content"), ["ascending", "descending"]);
  assert.deepEqual(directionsOf("ship_by"), ["ascending", "descending"]);
});

test("a key is added with the first field not used, in its first direction, and the last key stays", () => {
  assert.deepEqual(withKey(legacyOrder()), [...legacyOrder(), key("name")]);
  assert.deepEqual(withKey([key("name")]).at(-1), key("content_orders", "descending"));
  assert.deepEqual(withKey([key("name"), key("content_orders")]).at(-1), key("order_content"));
  const two = [key("name"), key("ship_by", "descending")];
  assert.deepEqual(withoutKey(two, 0), [key("ship_by", "descending")]);
  assert.deepEqual(withoutKey([key("name")], 0), [key("name")]);
});

test("a key moves up or down past its neighbour, and not past the ends", () => {
  const three = [key("total_quantity", "descending"), key("name"), key("ship_by")];
  assert.deepEqual(withMove(three, 1, -1), [three[1], three[0], three[2]]);
  assert.deepEqual(withMove(three, 1, 1), [three[0], three[2], three[1]]);
  assert.deepEqual(withMove(three, 0, -1), three);
  assert.deepEqual(withMove(three, 2, 1), three);
});

test("a field another key sorts by trades places with it, so each field is there once", () => {
  const keys = [key("total_quantity", "descending"), key("name")];
  assert.deepEqual(withChange(keys, 1, key("total_quantity")), [
    key("name", "descending"),
    key("total_quantity"),
  ]);
  assert.deepEqual(withChange(keys, 0, key("courier", "descending")), [
    key("courier", "descending"),
    key("name"),
  ]);
});

test("the summary says an order in the window's words: each field's name, each direction, the legacy order", () => {
  const engine = readFileSync(new URL("../../crates/engine/src/label_order.rs", import.meta.url), "utf8");
  const pascal = (snake) => snake.replace(/(^|_)(\w)/g, (_, __, letter) => letter.toUpperCase());
  for (const field of sortFields) {
    assert.ok(engine.includes(`SortField::${pascal(field.value)} => "${field.label}"`), field.value);
  }
  for (const [type, words] of Object.entries(texts.labelOrder.directions)) {
    for (const [direction, said] of Object.entries(words)) {
      const arm = `(FieldKind::${pascal(type)}, Direction::${pascal(direction)}) => "${said}"`;
      assert.ok(engine.includes(arm), arm);
    }
  }
  assert.ok(engine.includes(`const LEGACY: &str = "${texts.labelOrder.legacy}";`));
  assert.ok(engine.includes(`const THEN_BY: &str = "${texts.labelOrder.thenByInLine}";`));
});
