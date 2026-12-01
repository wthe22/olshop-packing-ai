// The fields and operators a condition can use, with their screen names: the boxes of Sort rules
// and Search. Apart from `texts.ts` because they are a table the code reads, not loose texts.

// The fields a condition can use,
// with the plain name and the field type that decides the operators and the value input.
export type FieldType = "text" | "number" | "time";

export const conditionFields: { value: string; label: string; type: FieldType }[] = [
  { value: "name", label: "Product name", type: "text" },
  { value: "display_name", label: "Display name", type: "text" },
  { value: "variation", label: "Variation", type: "text" },
  { value: "seller_sku", label: "Seller SKU", type: "text" },
  { value: "line_quantity", label: "Line quantity", type: "number" },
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

// The operators a text field takes. `is_empty` reads *is unknown* on the courier and the
// tracking ID, which are empty when the label did not name them.
export function textOperators(field: string): { value: string; label: string }[] {
  const unknown = field === "courier" || field === "tracking_id";
  return [
    { value: "contains", label: "contains" },
    { value: "equals", label: "equals" },
    { value: "starts_with", label: "starts with" },
    { value: "is_empty", label: unknown ? "is unknown" : "is empty" },
  ];
}

// The operators a number or date/time field takes.
export const numberOperators: { value: string; label: string }[] = [
  { value: "=", label: "=" },
  { value: "!=", label: "≠" },
  { value: "<", label: "<" },
  { value: "<=", label: "≤" },
  { value: ">", label: ">" },
  { value: ">=", label: "≥" },
];
