// The boxes of a condition and the shape Rust sends and takes: each value kind and the box of items go
// over and come back, and an *is empty* row is `==` with no text. Pure logic; no window opens.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { courierValue, fromRustTree, newBox, newItemsBox, newRow, removePart, toRustTree } = await import("../src/lib/conditions.ts");

const row = (field, operator, value, not = false) => ({ Row: { not, field, operator, value } });

test("a tree from Rust comes back to Rust unchanged", () => {
  const rust = {
    root: {
      kind: "all",
      not: false,
      items: null,
      children: [
        row("name", "contains", { text: "sepatu" }),
        row("courier", "==", { text: "" }, true),
        {
          Group: {
            kind: "any",
            not: true,
            items: null,
            children: [
              row("total_quantity", ">=", { number: 2 }),
              row("ship_by", "<", { time: "2026-10-07" }),
            ],
          },
        },
        {
          Group: {
            kind: "all",
            not: false,
            items: "any",
            children: [row("name", "contains", { text: "sepatu" }), row("quantity", "==", { number: 2 })],
          },
        },
      ],
    },
  };
  const ui = fromRustTree(rust);
  assert.deepEqual(ui.root.children[1], {
    kind: "row",
    not: true,
    field: "courier",
    operator: "is_empty",
    value: "",
  });
  assert.deepEqual(toRustTree(ui), rust);
});

test("a number or date with not says it by its operator, or stands in a box None of these", () => {
  const group = (kind, children, rest = {}) => ({ Group: { kind, not: false, items: null, ...rest, children } });
  const none = (child) => group("any", [child], { not: true });
  const two = { number: 2 };
  const day = { time: "2026-10-07" };
  const cases = [
    [row("total_quantity", "==", two, true), row("total_quantity", "!=", two)],
    [row("total_quantity", "<", two, true), row("total_quantity", ">=", two)],
    [row("distinct_items", "<=", two, true), row("distinct_items", ">", two)],
    [row("ship_by", "==", day, true), row("ship_by", "!=", day)],
    [row("ship_by", "<", day, true), none(row("ship_by", "<", day))],
    [row("quantity", "==", two, true), none(row("quantity", "==", two))],
    [
      group("all", [row("quantity", ">", two, true)], { items: "any" }),
      group("all", [row("quantity", "<=", two)], { items: "any" }),
    ],
  ];
  for (const [rust, want] of cases) {
    const ui = fromRustTree({ root: group("all", [rust]).Group });
    assert.deepEqual(toRustTree(ui).root.children, [want]);
  }
});

test("a condition taken out takes the boxes it leaves empty with it, never the outer one", () => {
  const root = newBox();
  const [first] = root.children;
  const inner = { ...newItemsBox(), children: [newBox()] };
  root.children.push(inner);
  removePart(root, inner.children[0].children[0]);
  assert.deepEqual(root.children, [first]);
  root.children.push(newRow("courier"));
  removePart(root, first);
  assert.deepEqual(root.children, [newRow("courier")]);
  removePart(root, root.children[0]);
  assert.deepEqual(root.children, []);
});

test("an is-empty row sends no text, whatever was typed before", () => {
  const ui = fromRustTree({
    root: { kind: "all", not: false, items: null, children: [row("tracking_id", "==", { text: "JY" })] },
  });
  assert.equal(ui.root.children[0].operator, "==");
  ui.root.children[0].operator = "is_empty";
  assert.deepEqual(toRustTree(ui).root.children[0], row("tracking_id", "==", { text: "" }));
});

test("a new box of items is about every item and has a row to fill in", () => {
  assert.deepEqual(toRustTree({ root: newItemsBox() }).root, {
    kind: "all",
    not: false,
    items: "all",
    children: [row("name", "contains", { text: "" })],
  });
});

test("a Courier row switches between a picked courier and typed text", () => {
  const couriers = [
    { code: "jnt", name: "J&T Express" },
    { code: "jnt-cargo", name: "J&T Cargo" },
    { code: "sicepat", name: "SiCepat" },
  ];
  const cases = [
    ["jnt-cargo", "==", "contains", "J&T Cargo"],
    ["sicepat", "==", "starts_with", "SiCepat"],
    ["cargo", "contains", "==", "jnt-cargo"],
    ["J&T", "starts_with", "==", "jnt"],
    ["anteraja", "contains", "==", "jnt"],
    ["", "is_empty", "==", "jnt"],
    ["J&T", "contains", "starts_with", "J&T"],
    ["gone", "==", "contains", "gone"],
  ];
  for (const [value, from, to, want] of cases) {
    assert.equal(courierValue(value, from, to, couriers), want, `${value}: ${from} → ${to}`);
  }
  assert.equal(courierValue("J&T", "contains", "==", []), "J&T", "no couriers loaded");
});
