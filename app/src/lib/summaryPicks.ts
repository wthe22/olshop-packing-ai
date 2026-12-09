// The items of a summary one row an item: each item's units over its variations, with the
// variations under it. Pure, so it is tested as a table.

import type { Pick, PickKey, Sort } from "./api/summary";

export interface PickGroup {
  name: string;
  units: number;
  // The item's variations in the order of the picks; one with no variation is an item without.
  variants: Pick[];
}

// The picks as items, in the picks' sort: by name as the picks come, or by the units of the whole
// item, items with as many units as the picks come.
export function pickGroups(rows: Pick[], sort: Sort<PickKey>): PickGroup[] {
  const groups = new Map<string, PickGroup>();
  for (const pick of rows) {
    const group = groups.get(pick.name) ?? { name: pick.name, units: 0, variants: [] };
    group.units += pick.units;
    group.variants.push(pick);
    groups.set(pick.name, group);
  }
  const list = [...groups.values()];
  if (sort.key === "units") {
    const sign = sort.direction === "ascending" ? 1 : -1;
    list.sort((a, b) => sign * (a.units - b.units));
  }
  return list;
}
