// The fields and operators a condition can use, with their screen names: the boxes of Sort rules
// and Search; and the fields the labels of a group PDF sort by. Apart from `texts.ts` because they
// are a table the code reads, not loose texts.

import type { SortField } from "./lib/api/rules";

// A field's type decides the operators and the value input.
export type FieldType = "text" | "number" | "time";

export interface ConditionField {
  value: string;
  label: string;
  type: FieldType;
  // An item's field; any other is the order's, and cannot stand in an items box.
  item?: true;
}

// The fields a condition can use.
export const conditionFields: ConditionField[] = [
  { value: "name", label: "Product name", type: "text", item: true },
  { value: "display_name", label: "Display name", type: "text", item: true },
  { value: "variant", label: "Variant", type: "text", item: true },
  { value: "sku", label: "Seller SKU", type: "text", item: true },
  { value: "quantity", label: "Item quantity", type: "number", item: true },
  { value: "total_quantity", label: "Total quantity", type: "number" },
  { value: "distinct_items", label: "Different items", type: "number" },
  { value: "courier", label: "Courier", type: "text" },
  { value: "account", label: "Account", type: "text" },
  { value: "shop", label: "Shop", type: "text" },
  { value: "address", label: "Address", type: "text" },
  { value: "order_id", label: "Order ID", type: "text" },
  { value: "tracking_id", label: "Tracking ID", type: "text" },
  { value: "ship_by", label: "Ship by", type: "time" },
];

// The operators a text field takes, each with its opposite, the same operator after `not `.
// `is_empty`, the window's own word for `== ""`, reads *is unknown* on the courier and the tracking
// ID, which are empty when the label did not name them.
export function textOperators(field: string): { value: string; label: string }[] {
  const unknown = field === "courier" || field === "tracking_id";
  return [
    { value: "contains", label: "contains" },
    { value: "not contains", label: "does not contain" },
    { value: "==", label: "equals" },
    { value: "not ==", label: "does not equal" },
    { value: "starts_with", label: "starts with" },
    { value: "not starts_with", label: "does not start with" },
    { value: "is_empty", label: unknown ? "is unknown" : "is empty" },
    { value: "not is_empty", label: unknown ? "is known" : "is not empty" },
  ];
}

// The operators a number or date/time field takes.
export const numberOperators: { value: string; label: string }[] = [
  { value: "==", label: "=" },
  { value: "!=", label: "≠" },
  { value: "<", label: "<" },
  { value: "<=", label: "≤" },
  { value: ">", label: ">" },
  { value: ">=", label: "≥" },
];

// The fields a label order sorts by: the two the legacy order is built from first, then the
// condition fields.
export const sortFields: { value: SortField; label: string; type: FieldType }[] = [
  { value: "content_orders", label: "Orders of the same content", type: "number" },
  { value: "order_content", label: "Order content", type: "text" },
  ...conditionFields.map(({ value, label, type }) => ({ value: value as SortField, label, type })),
];
