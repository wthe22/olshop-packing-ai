// The texts of the orders that appear more than once in a batch or were saved before, part of
// `texts` (`texts.repeats`): shown on the New batch screen after a read, on the Plan screen, and
// the copies left out and the dates before on the Day screen too.

import { count, listed } from "./count";
import type { Difference } from "./lib/api/batch";

const DIFFERS: Record<Difference, string> = {
  tracking_id: "the tracking ID",
  courier: "the courier",
  line_count: "the item lines",
  page_count: "the page count",
  pages: "the pages",
};

// The same, as a table's cell under *Label*.
const CELLS: Record<Difference, string> = {
  tracking_id: "Tracking ID differs",
  courier: "Courier differs",
  line_count: "Item lines differ",
  page_count: "Page count differs",
  pages: "Pages differ",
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
  // The copies left out, on New batch, the Plan screen and a Day card's foot, where the pages in no
  // copy count too: the fold's line, then the table it opens, its columns, a copy's pages and the copy
  // kept when it is a saved batch's or none.
  leftOut: (copies: number, pages = 0) =>
    [copies > 0 ? count(copies, "copy", "copies") : null, pages > 0 ? count(pages, "page", "pages") : null]
      .filter((part) => part !== null)
      .join(" and ") + " left out",
  leftOutColumns: { order: "Order", leftOut: "Left out", kept: "Copy kept", pages: "Pages in no copy", why: "Why" },
  pages: (start: number, end: number) => (start === end ? `p. ${start}` : `p. ${start}–${end}`),
  keptBatch: (batch: number) => `batch ${batch}'s copy`,
  keptNone: "none",
  // *Check*: the batch's orders saved on the dates before, a warning only.
  earlierHead: "Saved on the 7 dates before",
  earlierNotChecked: "not checked",
  earlierChecking: "checking",
  earlierNone: "none",
  check: "Check",
  // The found orders folded into one line, on New batch, the Day screen and the Plan screen, an order
  // counted once however many dates saved it.
  earlierFound: (orders: number) => `${count(orders, "order", "orders")} saved on the 7 dates before`,
  // Its count of the orders whose every saved label is the same as this batch's (true repeats, which
  // risk shipping twice) and of the rest; the dates, once, when every order has the same; the table it
  // opens, its columns, and an order's label: the same, or what differs and on which dates.
  earlierSplit: (same: number, differ: number) =>
    [same > 0 ? `${same} the same on every date` : null, differ > 0 ? `${differ} differ on some date` : null]
      .filter((part) => part !== null)
      .join(" · "),
  earlierEach: (dates: string) => `each on ${dates}`,
  earlierColumns: { order: "Order", savedOn: "Saved on", label: "Label" },
  earlierSame: "Same",
  earlierEvery: "every date",
  earlierDiffers: (what: Difference, on: string | null) => (on === null ? CELLS[what] : `${CELLS[what]} on ${on}`),
  // The tick beside *Read labels*: the read checks too, before the plan; and its line while it does.
  checkBefore: "Check the 7 dates before",
  checkBeforeTitle: "After the read, look for this batch's orders on the 7 dates before",
  checking: "Checking the 7 dates before",
} as const;
