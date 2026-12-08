// A label order as the screens edit it: said in one line with the words of each field's type, a
// key added with a field not used yet, a field taken from another key trading places with it, and
// the last key kept. Pure logic; no window opens and nothing is read or written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { defaultOrder, describe, withChange, withKey, withoutKey } from "../src/lib/labelOrder.ts";

const key = (field, direction = "ascending") => ({ field, direction });

test("an order is said in one line, each direction in its field's words", () => {
  const cases = [
    [defaultOrder(), "Orders of the same content High to low"],
    [
      [key("total_quantity", "descending"), key("distinct_items", "descending"), key("name")],
      "Total quantity High to low, then by Different items High to low, then by Product name A to Z",
    ],
    [[key("ship_by", "descending"), key("courier", "descending")], "Ship by Latest first, then by Courier Z to A"],
  ];
  for (const [keys, want] of cases) assert.equal(describe(keys), want);
});

test("a key is added with the first field not used, and the last key stays", () => {
  assert.deepEqual(withKey(defaultOrder()), [...defaultOrder(), key("name")]);
  assert.deepEqual(withKey([key("name"), key("content_orders")]).at(-1), key("display_name"));
  const two = [key("name"), key("ship_by", "descending")];
  assert.deepEqual(withoutKey(two, 0), [key("ship_by", "descending")]);
  assert.deepEqual(withoutKey([key("name")], 0), [key("name")]);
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
