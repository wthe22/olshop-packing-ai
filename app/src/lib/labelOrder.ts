// A label order as the screens edit it: the keys in a line, the legacy order, a key added, changed,
// moved or removed with each field once, and the order said in one line. Pure, so it is tested
// without a window; the sorting itself is the back end's.

import type { Direction, SortField, SortKey } from "./api/rules";
import { sortFields } from "../fields";
import { texts } from "../texts";

// The order of before, and of a rule whose file has none: the orders of the same content, most
// first, then the order content A to Z.
export function legacyOrder(): SortKey[] {
  return [
    { field: "content_orders", direction: "descending" },
    { field: "order_content", direction: "ascending" },
  ];
}

export function isLegacy(keys: SortKey[]): boolean {
  const legacy = legacyOrder();
  return (
    keys.length === legacy.length &&
    keys.every((key, at) => key.field === legacy[at].field && key.direction === legacy[at].direction)
  );
}

export function fieldLabel(field: SortField): string {
  return sortFields.find((entry) => entry.value === field)?.label ?? field;
}

function fieldType(field: SortField) {
  return sortFields.find((entry) => entry.value === field)?.type ?? "text";
}

// The words of a direction for `field`: *High to low* for a number, *A to Z* for a text.
export function directionLabel(field: SortField, direction: Direction): string {
  return texts.labelOrder.directions[fieldType(field)][direction];
}

// The two directions of `field` in the order its switch shows them: a number's most first, a text's
// and a date's A to Z and earliest first.
export function directionsOf(field: SortField): Direction[] {
  return fieldType(field) === "number" ? ["descending", "ascending"] : ["ascending", "descending"];
}

// The order in one line: `Total quantity High to low, then by Product name A to Z`, or `Legacy
// order`.
export function describe(keys: SortKey[]): string {
  if (isLegacy(keys)) return texts.labelOrder.legacy;
  return keys
    .map((key) => `${fieldLabel(key.field)} ${directionLabel(key.field, key.direction)}`)
    .join(`, ${texts.labelOrder.thenByInLine} `);
}

// The keys with one more at the end: the first field not used yet, in its first direction.
export function withKey(keys: SortKey[]): SortKey[] {
  const free = sortFields.find((entry) => !keys.some((key) => key.field === entry.value));
  return free ? [...keys, { field: free.value, direction: directionsOf(free.value)[0] }] : keys;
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

// The keys with the one at `at` traded with its neighbour above (`by` -1) or below (1).
export function withMove(keys: SortKey[], at: number, by: -1 | 1): SortKey[] {
  const to = at + by;
  if (to < 0 || to >= keys.length) return keys;
  const moved = [...keys];
  [moved[at], moved[to]] = [moved[to], moved[at]];
  return moved;
}

// The keys without the one at `at`; the last key stays.
export function withoutKey(keys: SortKey[], at: number): SortKey[] {
  return keys.length > 1 ? keys.filter((_, index) => index !== at) : keys;
}
