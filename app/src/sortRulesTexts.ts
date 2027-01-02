// The Sort rules screen's texts, part of `texts` (`texts.sortRules`): the rule row, the label groups
// with their boxes, and the file editor.

import type { Question } from "./lib/confirm.svelte";

export const sortRulesTexts = {
  title: "Sort rules",
  hint: "An order goes into the first group it matches.",
  // Drawn after a plus icon.
  newRule: "New rule",
  rename: "Rename",
  deleteRule: "Delete",
  // A rule's tab: the one the newest batch was sorted by, and one that is disabled.
  lastUsed: "last used",
  off: "disabled",
  // The state of the shown rule's switch, and what it means for the Sort screen's list of rules.
  enabled: "Enabled",
  disabled: "Disabled",
  offered: "Can be picked for a new batch.",
  notOffered: "Cannot be picked for a new batch.",
  // Why the switch or **Delete** cannot be used.
  keptOnlyOn: "This is the only enabled rule. Enable another one first.",
  keptLast: "This is the only rule. A new batch needs one.",
  // What the question about changes not saved names: the rule shown, or the file edited as text.
  theRule: (rule: string) => `the sort rule ${rule}`,
  theFile: "the file",
  // The groups card's head: the groups, and the count column while a batch is open.
  groups: "Groups",
  inBatchHead: (n: number) => `In batch ${n}`,
  ruleName: "Rule name",
  // **+ New rule** starts with one group `Z Lainnya`, or copies the rule shown.
  copyRule: "Copy this rule",
  create: "Create",
  renameTo: "Rename",
  // Why a rule name is refused, by `ruleNameProblem`.
  ruleNameProblems: {
    empty: "A rule needs a name.",
    exists: "A rule with that name is already there.",
    custom: "A rule name cannot start with \"Custom -\". That is used for a rule changed for one batch.",
  },
  askDeleteRule: (rule: string): Question => ({
    title: `Delete the sort rule ${rule}?`,
    body: "Saved batches keep the rule they were saved with.",
    warning: true,
    ok: "Delete",
  }),
  code: "Code",
  name: "Name",
  // A group's filter shown as boxes or as text.
  boxes: "Boxes",
  textMode: "Text",
  // Why **Boxes** and **Save** cannot be pressed: a mistake stands in red.
  fixMistake: "Fix the mistake in red first",
  takesRest: "No filter: takes all other orders",
  // Drawn after a plus icon.
  addGroup: "New group",
  editFile: "Edit file as text",
  unsaved: "Unsaved changes",
  fileText: "config.toml",
  cancel: "Cancel",
  save: "Save",
  delete: "Delete",
  askDelete: (code: string, name: string): Question => ({
    title: `Delete group ${`${code} ${name}`.trim()}?`,
    body: null,
    warning: true,
    ok: "Delete",
  }),
  moveUp: "Move up",
  moveDown: "Move down",
  // Why a group beside the one with no filter cannot trade places with it.
  restStaysLast: "The group with no filter stays last",
  // What a box says of its conditions.
  allOf: "All of these",
  anyOf: "Any of these",
  noneOf: "None of these",
  notAllOf: "Not all of these",
  // A box of items says first which items of the order it is about, then, once it has two conditions
  // or more, how many of them such an item matches.
  everyItem: "Every item",
  anyItem: "At least one item",
  noItem: "No item",
  notEveryItem: "Not every item",
  matchesAll: "matches all of these",
  matchesAny: "matches any of these",
  // Each drawn after a plus icon.
  addCondition: "Condition",
  addBox: "Condition group",
  addItemsBox: "Item conditions",
  // The × of a row and of a box.
  remove: "Remove",
  // The fold under a typed filter, and what it shows.
  helpExamples: "Examples",
  examples: [
    "items.all(name.contains(\"sepatu\") and name.contains(\"samping\"))",
    "items.all(name.contains(\"sepatu\") and (variant == \"\" or variant.contains(\"hitam\")))",
    "items.any(name.contains(\"spion\") or name.contains(\"knalpot\"))",
    "not items.any(name.contains(\"sepatu\"))",
    "total_quantity == 1",
    "tracking_id.starts_with(\"JY\")",
    "courier != \"jnt-express\"",
    "courier == \"\"",
    "ship_by < \"2026-10-07\"",
  ],
} as const;
