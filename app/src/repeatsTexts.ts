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

export const repeatsTexts = {
  // The file list's line beside a file that holds a repeat.
  alsoIn: (orders: number, others: number[]) =>
    others.length === 0
      ? `${count(orders, "order", "orders")} twice in this file`
      : `${count(orders, "order", "orders")} also in ${others.length === 1 ? "file" : "files"} ${listed(others)}`,
  // Under the list: the repeats whose copies print the same, kept once. "2 orders repeat, every copy
  // the same: 2 copies left out (file 1: 1, file 2: 1)."
  sameLeftOut: (orders: number, copies: number, byFile: [number, number][]) =>
    `${count(orders, "order repeats", "orders repeat")}, every copy the same: ${count(copies, "copy", "copies")} left out (${byFile.map(([file, n]) => `file ${file}: ${n}`).join(", ")}).`,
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
  // A copy left out, on the Plan screen's list.
  leftOutLine: (order: string, file: number, page: number, keptFile: number, keptPage: number) =>
    `${order} · file ${file} p. ${page} · the copy in file ${keptFile} p. ${keptPage} stays`,
  leftOutNone: (order: string, file: number, page: number) => `${order} · file ${file} p. ${page} · every copy left out`,
  leftOutKept: (order: string, file: number, page: number, batch: number) =>
    `${order} · file ${file} p. ${page} · batch ${batch}'s copy stays`,
  // Under the list: the orders a batch of the date saved, printing the same.
  // *Check*: the batch's orders saved on the dates before, a warning only.
  earlierHead: "Saved on the 7 dates before",
  earlierNotChecked: "not checked",
  earlierNone: "none",
  check: "Check",
  earlierLine: (order: string, day: string, batch: number, what: Difference | null) =>
    `${order} · ${day}, batch ${batch} · ${what ? `differs: ${DIFFERS[what]}` : "the same label"}`,
  // The found orders folded into one line, on New batch, the Day screen and the Plan screen.
  earlierFound: (orders: number) => `${count(orders, "order", "orders")} saved on the 7 dates before ▸`,
  // The tick beside *Read labels*: the read checks too, before the plan; and its line while it does.
  checkBefore: "Check the 7 dates before",
  checkBeforeTitle: "After the read, look for this batch's orders on the 7 dates before",
  checking: "Checking the 7 dates before",
  // The Day screen's *Check*, on its hover: the date's orders.
  dayCheckTitle: "Look for this date's orders on the 7 dates before",
} as const;
