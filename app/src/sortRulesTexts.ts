// The Sort rules screen's texts, part of `texts` (`texts.sortRules`): the rule row, the label groups
// with their boxes, and the file editor.

import type { Question } from "./lib/confirm.svelte";

export const sortRulesTexts = {
  title: "Sort rules",
  hint: "Order matters: an order goes to the first group whose filter matches.",
  rule: "Rule",
  // Drawn after a plus icon.
  newRule: "New rule",
  rename: "Rename",
  deleteRule: "Delete",
  // A rule's tab: the one the newest batch was sorted by, and one that is switched off.
  lastUsed: "last used",
  off: "off",
  // The switch on the shown rule's card, and the line beside it.
  offer: "Offer on New batch",
  on: "On",
  offWord: "Off",
  offered: "New batch offers this rule.",
  notOffered: "Kept, but New batch does not offer it.",
  // Why the switch or **Delete** cannot be used.
  keptOnlyOn: "The only rule that is on: a new batch needs one.",
  keptLast: "The last rule cannot be deleted.",
  askDiscard: (rule: string): Question => ({
    title: `Discard the changes to ${rule}?`,
    body: "They are not saved yet and will be lost.",
    warning: true,
    ok: "Discard",
  }),
  // What that question names while the file is edited as text.
  theFile: "the file",
  // The groups card's head: the groups, and the count column while a batch is open.
  groups: "Group",
  inBatchHead: (n: number) => `In batch ${n}`,
  ruleName: "Rule name",
  // **+ New rule** starts with one group `Z Lainnya`, or copies the rule shown.
  copyOf: (rule: string) => `a copy of ${rule}`,
  create: "Create",
  renameTo: "Rename",
  // Why a rule name is refused, by `ruleNameProblem`.
  ruleNameProblems: {
    empty: "A rule needs a name.",
    exists: "A rule with that name is already there.",
    custom: "A name that starts with Custom - is kept for a plan changed for one batch.",
  },
  askDeleteRule: (rule: string): Question => ({
    title: `Delete the sort rule ${rule}?`,
    body: "Saved batches keep the rule they were saved with.",
    warning: true,
    ok: "Delete",
  }),
  code: "Code",
  name: "Name",
  // A filter shown as boxes or as text: the Plan screen's one-off group switches with a button,
  // a group of the rule with two side by side.
  boxes: "Boxes",
  textView: "Text view",
  textMode: "Text",
  takesRest: "No filter: takes the rest",
  // Drawn after a plus icon.
  addGroup: "Add group",
  editFile: "Edit file as text",
  unsaved: "Unsaved changes",
  fileText: "File text",
  cancel: "Cancel",
  save: "Save",
  delete: "Delete",
  askDelete: (code: string): Question => ({
    title: `Delete group ${code}?`,
    body: null,
    warning: true,
    ok: "Delete",
  }),
  moveUp: "Move up",
  moveDown: "Move down",
  // The boxes: **All of these** / **Any of these**, rows and boxes inside boxes.
  allOf: "All of these",
  anyOf: "Any of these",
  addCondition: "+ condition",
  addBox: "+ group",
  removeBox: "× group",
  not: "not",
  helpExamples: "Help: examples",
  // The filter language examples shown by *Help: examples*.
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
