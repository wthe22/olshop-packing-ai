// The label order's texts, part of `texts` (`texts.labelOrder`): the editor the Sort rules and Plan
// screens share, and the order said in one line.

import type { Direction } from "./lib/api/rules";
import type { FieldType } from "./fields";

export const labelOrderTexts = {
  // The rule's own line, over its groups, and the Plan screen's line over the table.
  head: "Label order",
  hint: "Inside each group PDF, for the groups without an order of their own. Labels still tied stay in the order read.",
  // The first key's words and each next one's: "Sort by Total quantity", "Then by Product name".
  sortBy: "Sort by",
  thenBy: "Then by",
  // Between two keys said in one line: "Total quantity High to low, then by Product name A to Z".
  thenByInLine: "then by",
  // Drawn after a plus icon: one more key.
  addKey: "Then by",
  removeKey: "Remove",
  lastKey: "A label order keeps at least one field",
  moveUp: "Move up",
  moveDown: "Move down",
  field: "Sort by",
  direction: "Direction",
  // The preset: the order of before, built from two fields; and the order said in one line.
  useLegacy: "Use legacy order",
  isLegacy: "The order is the legacy order",
  legacy: "Legacy order",
  // The Plan screen's line: the order in words, then a button that opens the editor and closes it.
  change: "Change",
  done: "Done",
  // A group's line: its own order, or the rule's (the batch's on the Plan screen).
  ownOrder: "Own label order",
  asRule: (order: string) => `Labels as the rule: ${order}`,
  asBatch: (order: string) => `Labels as the batch: ${order}`,
  // The tag of a Plan row whose group has its own order.
  ownTag: "own label order",
  // The words of a direction, by the field's type.
  directions: {
    number: { ascending: "Low to high", descending: "High to low" },
    text: { ascending: "A to Z", descending: "Z to A" },
    time: { ascending: "Earliest first", descending: "Latest first" },
  } satisfies Record<FieldType, Record<Direction, string>>,
} as const;
