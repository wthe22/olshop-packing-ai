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
  // The copies left out, on New batch, the Plan screen and a Day card's foot, where the pages in no
  // copy count too: the fold's line, then a line each.
  leftOut: (copies: number, pages = 0) =>
    [copies > 0 ? count(copies, "copy", "copies") : null, pages > 0 ? count(pages, "page", "pages") : null]
      .filter((part) => part !== null)
      .join(" and ") + " left out",
  // "labels_3.pdf p. 12–13": a copy's file and pages.
  where: (file: string, start: number, end: number) =>
    start === end ? `${file} p. ${start}` : `${file} p. ${start}–${end}`,
  // "580000000000000042 · labels_3.pdf p. 12–13 · the copy in labels_1.pdf p. 4 stays".
  leftOutLine: (order: string, where: string, kept: string) => `${order} · ${where} · the copy in ${kept} stays`,
  leftOutNone: (order: string, where: string) => `${order} · ${where} · every copy left out`,
  leftOutKept: (order: string, where: string, batch: number) => `${order} · ${where} · batch ${batch}'s copy stays`,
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
  // risk shipping twice) and of the rest; the table it opens, its columns, an order's dates (one
  // written out with its batches, more as a run) and what its label differs in, and on which dates.
  earlierSplit: (same: number, differ: number) =>
    [same > 0 ? `${same} the same on every date` : null, differ > 0 ? `${differ} differ on some date` : null]
      .filter((part) => part !== null)
      .join(" · "),
  earlierColumns: { order: "Order", savedOn: "Saved on", differs: "Differs" },
  earlierOn: (day: string, batches: number[]) =>
    `${day}, ${batches.length === 1 ? "batch" : "batches"} ${listed(batches)}`,
  earlierRun: (dates: number, from: string, to: string) => `${dates} dates, ${from} to ${to}`,
  earlierSame: "Same label",
  earlierEvery: "every date",
  earlierDiffers: (what: Difference, on: string | null) => (on === null ? CELLS[what] : `${CELLS[what]} on ${on}`),
  // The tick beside *Read labels*: the read checks too, before the plan; and its line while it does.
  checkBefore: "Check the 7 dates before",
  checkBeforeTitle: "After the read, look for this batch's orders on the 7 dates before",
  checking: "Checking the 7 dates before",
} as const;
