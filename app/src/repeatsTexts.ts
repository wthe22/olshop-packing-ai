// The texts of the orders that appear more than once in a batch, part of `texts` (`texts.repeats`):
// shown on the New batch screen after a read, and the Plan screen's list of the copies left out.

import { count, listed } from "./count";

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
    "Printed again with something else, as after a change of shipping. Check the order in the seller centre and pick the copy to save, or leave it out and save it in a later batch.",
  difference: (what: "tracking_id" | "line_count" | "page_count" | "pages") =>
    `Differs: ${{ tracking_id: "the tracking ID", line_count: "the item lines", page_count: "the page count", pages: "the pages" }[what]}`,
  copy: (file: number, page: number) => `File ${file} p. ${page}`,
  leaveOut: "Leave out, save it later",
  // Beside *Continue to the plan* while a changed order has no pick.
  pickAll: "Pick a copy of each changed order.",
  continue: "Continue to the plan",
  // A copy left out, on the Plan screen's list.
  leftOutLine: (order: string, file: number, page: number, keptFile: number, keptPage: number) =>
    `${order} · file ${file} p. ${page} · the copy in file ${keptFile} p. ${keptPage} stays`,
  leftOutNone: (order: string, file: number, page: number) => `${order} · file ${file} p. ${page} · every copy left out`,
} as const;
