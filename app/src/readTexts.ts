// The texts of a stopped read on New batch (new-batch.md › Reading): each problem's short name on
// its file's row, its pages and what to do when opened, and the line under the list; part of
// `texts` (`texts.readProblems`).

import { count, listed } from "./count";

export const readTexts = {
  problemName: {
    not_pdf: "Not a readable PDF",
    no_order_id: "No Order ID",
    continues_nothing: "Page without a label",
    continues_another: "Order mixed up",
    no_slip: "No packing slip",
    packing_list: "Packing list, not a label",
  },
  problemHelp: {
    not_pdf: "It may be damaged or still downloading. Download it again.",
    no_order_id: "It does not look like a label download the app knows. Check the file.",
    continues_nothing: "It carries no label and continues none. Download the labels again.",
    no_slip: "In the seller centre, download the labels again with Shipping label + Packing slip.",
    packing_list: "The shop's list is no shipping label. Remove it from the file and read again.",
  },
  // Two files that hold the same orders, every copy printing the same: "Same 200 orders as file 17".
  sameOrders: (orders: number, files: number[]) =>
    `Same ${count(orders, "order", "orders")} as ${files.length === 1 ? "file" : "files"} ${listed(files)}`,
  sameOrdersHelp: "One of them may be a reprint. Take one off and read again.",
  mixedUp: (order: string, copyOf: string) =>
    `Order ${order} follows the label of order ${copyOf}. Download the labels again.`,
  // "page 3", "pages 1–4, 7".
  problemPages: (pages: number[], list: string) => `${pages.length === 1 ? "page" : "pages"} ${list}`,
  // A row's marker when its file has more than one problem.
  problems: (n: number) => count(n, "problem", "problems"),
  // The line under the list after a stopped read.
  stopped: (problems: number, files: number) =>
    `Not read: ${count(problems, "problem", "problems")}${files > 0 ? ` in ${count(files, "file", "files")}` : ""}. Fix or remove the files and read again.`,
  details: "Details",
};
