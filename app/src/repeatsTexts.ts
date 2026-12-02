// The Repeated orders screen's texts, part of `texts` (`texts.repeats`): the orders that appear more
// than once in the batch, and the copy of each that stays.

import { count } from "./count";

// "1", "1 and 3", "1, 2 and 3".
function listed(numbers: number[]): string {
  return numbers.length < 2
    ? numbers.join("")
    : `${numbers.slice(0, -1).join(", ")} and ${numbers[numbers.length - 1]}`;
}

export const repeatsTexts = {
  title: "Repeated orders in this batch",
  back: "Back",
  // "14 orders appear more than once · 14 extra copies · 14 extra pages · 3 of 5 files".
  summary: (orders: number, extra: number, pages: number, files: number, all: number) =>
    `${count(orders, "order appears", "orders appear")} more than once · ${count(extra, "extra copy", "extra copies")} · ${count(pages, "extra page", "extra pages")} · ${files} of ${all} files`,
  // "Group 1 · files 1 and 3 · 10 orders", "Group 2 · file 2 only · 4 orders".
  group: (n: number, files: number[], orders: number) =>
    `Group ${n} · ${files.length === 1 ? `file ${files[0]} only` : `files ${listed(files)}`} · ${count(orders, "order", "orders")}`,
  file: "File",
  pages: "Pages",
  copies: "Copies",
  kept: "Kept",
  leftOut: "Left out",
  keepFirst: "Keep the first copies",
  keepLast: "Keep the last copies",
  takeOut: (file: number) => `Take file ${file} out`,
  // Every copy of the group's orders left out, while the owner checks them first.
  leaveOutAll: "Leave out every copy",
  // An order's own radio that keeps none of its copies.
  none: "none",
  onlyHere: (file: number, orders: number) =>
    `File ${file} also holds ${count(orders, "order that is", "orders that are")} in no other file.`,
  byHand: "Chosen by hand",
  orders: (n: number) => count(n, "order", "orders"),
  difference: (what: "tracking_id" | "line_count" | "page_count" | "pages" | null) =>
    what === null
      ? "same"
      : `differs: ${{ tracking_id: "the tracking ID", line_count: "the item lines", page_count: "the page count", pages: "the pages" }[what]}`,
  copy: (file: number, page: number) => `file ${file} p. ${page}`,
  // "14 copies are left out; 986 of 1000 pages go on to the plan."
  foot: (left: number, pages: number, all: number) =>
    `${count(left, "copy is", "copies are")} left out; ${pages} of ${all} pages go on to the plan.`,
  continue: "Continue to the plan",
  // A copy left out, on the Plan screen's list.
  leftOutLine: (order: string, file: number, page: number, keptFile: number, keptPage: number) =>
    `${order} · file ${file} p. ${page} · the copy in file ${keptFile} p. ${keptPage} stays`,
  leftOutNone: (order: string, file: number, page: number) => `${order} · file ${file} p. ${page} · every copy left out`,
  // The file list's chip and line beside a file that holds a repeat.
  chip: (group: number) => `G${group}`,
  alsoIn: (orders: number, others: number[]) =>
    others.length === 0
      ? `${count(orders, "order", "orders")} twice in this file`
      : `${count(orders, "order", "orders")} also in file ${listed(others)}`,
  review: "Review the repeats",
} as const;
