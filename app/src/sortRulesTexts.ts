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
  groups: "Group",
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
  addGroup: "Add group",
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
  // The boxes: **All of these** / **Any of these**, rows and boxes inside boxes.
  allOf: "All of these",
  anyOf: "Any of these",
  addCondition: "+ condition",
  addBox: "+ group",
  removeBox: "× group",
  // A row's ×.
  removeCondition: "Remove",
  not: "not",
  // The fold under a typed filter, and what it shows.
  helpExamples: "Examples",
  examples: [
    "name contains \"sepatu\"",
    "total_quantity = 1",
    "tracking_id starts_with \"JY\"",
    "courier equals \"jnt-express\"",
    "courier is_empty",
    "ship_by < \"2026-10-07\"",
    "not name contains \"sepatu\" and (name contains \"spion\" or name contains \"knalpot\")",
  ],
} as const;
