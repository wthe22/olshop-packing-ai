// A label order as the screens edit it: the keys in a line, the default order, a key added,
// changed or removed with each field once, and the order said in one line. Pure, so it is tested
// without a window; the sorting itself is the back end's.

import type { Direction, SortField, SortKey } from "./api/rules";
import { sortFields } from "../fields";
import { texts } from "../texts";

// The order of a rule with none written: the orders of the same content, most first.
export function defaultOrder(): SortKey[] {
  return [{ field: "content_orders", direction: "descending" }];
}

export function fieldLabel(field: SortField): string {
  return sortFields.find((entry) => entry.value === field)?.label ?? field;
}

// The words of a direction for `field`: *High to low* for a number, *A to Z* for a text.
export function directionLabel(field: SortField, direction: Direction): string {
  const type = sortFields.find((entry) => entry.value === field)?.type ?? "text";
  return texts.labelOrder.directions[type][direction];
}

// The order in one line: `Total quantity High to low, then by Product name A to Z`.
export function describe(keys: SortKey[]): string {
  return keys
    .map((key) => `${fieldLabel(key.field)} ${directionLabel(key.field, key.direction)}`)
    .join(`, ${texts.labelOrder.thenBy} `);
}

// The keys with one more at the end: the first field not used yet, low to high.
export function withKey(keys: SortKey[]): SortKey[] {
  const free = sortFields.find((entry) => !keys.some((key) => key.field === entry.value));
  return free ? [...keys, { field: free.value, direction: "ascending" }] : keys;
}

// The keys with the key at `at` changed. A field another key sorts by trades places with it, so
// each field stays once.
export function withChange(keys: SortKey[], at: number, key: SortKey): SortKey[] {
  const other = keys.findIndex((each, index) => index !== at && each.field === key.field);
  return keys.map((each, index) => {
    if (index === at) return key;
    if (index === other) return { ...each, field: keys[at].field };
    return each;
  });
}

// The keys without the one at `at`; the last key stays.
export function withoutKey(keys: SortKey[], at: number): SortKey[] {
  return keys.length > 1 ? keys.filter((_, index) => index !== at) : keys;
}
