// The texts of the orders that appear more than once in a batch or were saved before, part of
// `texts` (`texts.repeats`): shown on the New batch screen after a read, on the Plan screen, and
// the dates before on the Day screen too.

import { count, listed } from "./count";
import type { Difference } from "./lib/api/batch";

const DIFFERS: Record<Difference, string> = {
  tracking_id: "the tracking ID",
  courier: "the courier",
  line_count: "the item lines",
  page_count: "the page count",
  pages: "the pages",
};

// The same, as a table's cell.
const CELLS: Record<Difference, string> = {
  tracking_id: "Tracking ID",
  courier: "Courier",
  line_count: "Item lines",
  page_count: "Page count",
  pages: "Pages",
};

export const repeatsTexts = {
  // The file list's line beside a file that holds a repeat.
  alsoIn: (orders: number, others: number[]) =>
    others.length === 0
      ? `${count(orders, "order", "orders")} twice in this file`
      : `${count(orders, "order", "orders")} also in ${others.length === 1 ? "file" : "files"} ${listed(others)}`,
  // The card of the orders whose copies differ.
  changedHead: "Changed orders",
  changedHelp:
    "Printed again with something else, as after a change of shipping. Check the order in the seller centre and pick the copy to save, or leave it out and save it in a later batch. An order saved earlier today keeps its batch's copy, or saves a new one too.",
  difference: (what: Difference) => `Differs: ${DIFFERS[what]}`,
  // A changed order that a batch of the date saved: its legend, and the choice that leaves it so.
  savedIn: (batch: number) => `Saved in batch ${batch}`,
  keep: (batch: number) => `Keep batch ${batch}'s`,
  copy: (file: number, page: number) => `File ${file} p. ${page}`,
  leaveOut: "Leave out, save it later",
  // Beside *Continue to the plan* while a changed order has no pick.
  pickAll: "Pick a copy of each changed order.",
  continue: "Continue",
  // A copy left out, on the list of the Plan screen and of New batch.
  leftOutLine: (order: string, file: number, page: number, keptFile: number, keptPage: number) =>
    `${order} · file ${file} p. ${page} · the copy in file ${keptFile} p. ${keptPage} stays`,
  leftOutNone: (order: string, file: number, page: number) => `${order} · file ${file} p. ${page} · every copy left out`,
  leftOutKept: (order: string, file: number, page: number, batch: number) =>
    `${order} · file ${file} p. ${page} · batch ${batch}'s copy stays`,
  // *Check*: the batch's orders saved on the dates before, a warning only.
  earlierHead: "Saved on the 7 dates before",
  earlierNotChecked: "not checked",
  earlierChecking: "checking",
  earlierNone: "none",
  check: "Check",
  // The found orders folded into one line, on New batch, the Day screen and the Plan screen, an order
  // counted once however many dates saved it.
  earlierFound: (orders: number) => `${count(orders, "order", "orders")} saved on the 7 dates before`,
  // The table it opens: its head's count of true repeats and of the rest, its columns, an order's
  // date and batch, and what its label there differs in.
  earlierSplit: (same: number, differ: number) =>
    [same > 0 ? `${same} the same label` : null, differ > 0 ? `${differ} differ` : null]
      .filter((part) => part !== null)
      .join(" · "),
  earlierColumns: { order: "Order", savedOn: "Saved on", differs: "Differs" },
  earlierSaved: (day: string, batch: number) => `${day}, batch ${batch}`,
  earlierDiffers: (what: Difference | null) => (what === null ? "Nothing: the same label" : CELLS[what]),
  // The tick beside *Read labels*: the read checks too, before the plan; and its line while it does.
  checkBefore: "Check the 7 dates before",
  checkBeforeTitle: "After the read, look for this batch's orders on the 7 dates before",
  checking: "Checking the 7 dates before",
} as const;
