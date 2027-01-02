// The boxes model of a condition and its conversion to and from the Rust
// `Tree`. Rust serialises a `Node` as
// `{"Group": …}` or `{"Row": …}` (serde's external tagging); the window uses a friendlier shape.

import { conditionFields, type FieldType } from "../fields";
import type { Courier } from "./api/couriers";

export type GroupKind = "all" | "any";

// Which items of the order an items box is about: every one, or at least one.
export type Quantifier = "all" | "any";

// The window's own operator for a text field compared with no text: its row has no value box, and
// goes to Rust as `==` with an empty value.
export const IS_EMPTY = "is_empty";

// A row: one comparison `field · operator · value`. `not` turns a text's around (*does not contain*);
// a number and a date have an operator for it, so theirs is never set.
export interface UiRow {
  kind: "row";
  not: boolean;
  field: string;
  operator: string;
  // The value as typed, without quotes; turned into the field's type when sent to Rust.
  value: string;
}

// A group: **All of these** (`and`) or **Any of these** (`or`), or with `not` **Not all of these** or
// **None of these**, holding rows and other groups. With
// `items` it is an items box: what it holds is about one and the same item, and is true of every item
// or of any item.
export interface UiGroup {
  kind: "group";
  groupKind: GroupKind;
  not: boolean;
  items: Quantifier | null;
  children: UiNode[];
}

export type UiNode = UiRow | UiGroup;

// One condition: a root group.
export interface UiTree {
  root: UiGroup;
}

export function newGroup(groupKind: GroupKind = "all"): UiGroup {
  return { kind: "group", groupKind, not: false, items: null, children: [] };
}

// An items box with one row to fill in.
export function newItemsBox(): UiGroup {
  return { ...newGroup(), items: "all", children: [newRow()] };
}

// A box of conditions with one row to fill in.
export function newBox(): UiGroup {
  return { ...newGroup(), children: [newRow()] };
}

export function newTree(): UiTree {
  return { root: newGroup() };
}

export function newRow(field = "name"): UiRow {
  return {
    kind: "row",
    not: false,
    field,
    operator: fieldType(field) === "text" ? "contains" : "==",
    value: "",
  };
}

// Take `part` out of `group`, wherever in it it stands, and a box that is left with nothing with it.
export function removePart(group: UiGroup, part: UiNode): void {
  const left: UiNode[] = [];
  for (const child of group.children) {
    if (child === part) continue;
    if (child.kind === "group") removePart(child, part);
    if (child.kind === "row" || child.children.length > 0) left.push(child);
  }
  if (left.length < group.children.length) group.children = left;
}

// A Courier row's value when its operator changes from `from` to `to`: *equals* (`==`) holds a picked
// courier's code, the other operators typed text that a filter compares with the names. A picked
// code becomes its courier's name; typed text picks the first courier whose name holds it.
export function courierValue(value: string, from: string, to: string, couriers: Courier[]): string {
  if (to === "==" && from !== "==") {
    const typed = value.trim().toLowerCase();
    const named = couriers.find((courier) => typed && courier.name.toLowerCase().includes(typed));
    return (named ?? couriers[0])?.code ?? value;
  }
  if (from === "==" && to !== "==") {
    return couriers.find((courier) => courier.code === value)?.name ?? value;
  }
  return value;
}

// An Account row's value when its operator changes to `to`: *equals* holds a picked account's name,
// so typed text becomes the first account whose name holds it; the other operators keep the text.
export function accountValue(value: string, to: string, accounts: string[]): string {
  if (to !== "==" || accounts.includes(value)) return value;
  const typed = value.trim().toLowerCase();
  const named = accounts.find((account) => typed && account.toLowerCase().includes(typed));
  return named ?? accounts[0] ?? value;
}

// The field's type; an unknown field reads as text.
export function fieldType(field: string): FieldType {
  return conditionFields.find((entry) => entry.value === field)?.type ?? "text";
}

interface RustGroup {
  kind: GroupKind;
  not: boolean;
  items: Quantifier | null;
  children: RustNode[];
}

type RustNode = { Group: RustGroup } | { Row: RustRow };

interface RustRow {
  not: boolean;
  field: string;
  operator: string;
  value: RustValue;
}

type RustValue = { text: string } | { number: number } | { time: string };

export function fromRustTree(raw: unknown): UiTree {
  const tree = raw as { root: RustGroup };
  return { root: fromRustGroup(tree.root) };
}

function fromRustGroup(group: RustGroup, inItems = false): UiGroup {
  const inside = inItems || group.items !== null;
  return {
    kind: "group",
    groupKind: group.kind,
    not: group.not,
    items: group.items,
    children: group.children.map((node) => fromRustNode(node, inside)),
  };
}

function fromRustNode(node: RustNode, inItems: boolean): UiNode {
  if ("Group" in node) {
    return fromRustGroup(node.Group, inItems);
  }
  const { not, field, operator, value } = node.Row;
  const empty = operator === "==" && "text" in value && value.text === "";
  const row: UiRow = {
    kind: "row",
    not,
    field,
    operator: empty ? IS_EMPTY : operator,
    value: valueString(value),
  };
  return not && fieldType(field) !== "text" ? withoutNot(row, inItems) : row;
}

// Each operator of a number or a date, and the one that says the opposite.
const OPPOSITE: Record<string, string> = {
  "==": "!=",
  "!=": "==",
  "<": ">=",
  ">=": "<",
  ">": "<=",
  "<=": ">",
};

// A number or date row with its `not` said by its operator. Two cannot be: an order with no date is
// neither before nor after one, and *no item has it* is not *one item has another*. They stand in a
// box, *None of these*.
function withoutNot(row: UiRow, inItems: boolean): UiNode {
  const plain = { ...row, not: false };
  const equality = row.operator === "==" || row.operator === "!=";
  const ofAnyItem = !inItems && conditionFields.some((field) => field.value === row.field && field.item);
  if (ofAnyItem || (fieldType(row.field) === "time" && !equality)) {
    return { ...newGroup("any"), not: true, children: [plain] };
  }
  return { ...plain, operator: OPPOSITE[row.operator] };
}

function valueString(value: RustValue): string {
  if ("text" in value) return value.text;
  if ("number" in value) return String(value.number);
  return value.time;
}

export function toRustTree(tree: UiTree): unknown {
  return { root: toRustGroup(tree.root) };
}

function toRustGroup(group: UiGroup): RustGroup {
  return {
    kind: group.groupKind,
    not: group.not,
    items: group.items,
    children: group.children.map(toRustNode),
  };
}

function toRustNode(node: UiNode): RustNode {
  if (node.kind === "group") {
    return { Group: toRustGroup(node) };
  }
  return {
    Row: {
      not: node.not,
      field: node.field,
      operator: node.operator === IS_EMPTY ? "==" : node.operator,
      value: rowValue(node),
    },
  };
}

function rowValue(row: UiRow): RustValue {
  if (row.operator === IS_EMPTY) return { text: "" };
  const type = fieldType(row.field);
  if (type === "number") {
    return { number: Number.parseInt(row.value || "0", 10) || 0 };
  }
  if (type === "time") {
    return { time: row.value };
  }
  return { text: row.value };
}
