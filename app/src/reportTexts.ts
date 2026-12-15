// The texts of a read's Warnings card, on New batch and the Plan screen (new-batch.md › After the
// read): a count of each kind, and the closed Details table of each file's pages and orders; part
// of `texts` (`texts.report`).

import { count, listed } from "./count";
import type { PageReason, SummaryKind } from "./lib/api/read";

// "J&T Express", "J&T Express or SiCepat", "IDX, J&T Express or SiCepat".
const either = (names: string[]) =>
  names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} or ${names[names.length - 1]}`;

export const reportTexts = {
  title: "Warnings",
  none: "No warnings",
  // One line of the summary.
  summary: {
    not_read: (n: number) => `Cannot read ${count(n, "page", "pages")}`,
    packing_list: (n: number) => `${count(n, "packing list page", "packing list pages")} left out`,
    missing_info: (n: number) => `Cannot read all info of ${count(n, "order", "orders")}`,
    courier_doubt: (n: number) => `${count(n, "order", "orders")} with conflicting courier clues`,
    typed: (n: number) => `${count(n, "order", "orders")} with values given by hand`,
    no_slip: (n: number) => `${n === 1 ? "1 order has" : `${n} orders have`} no packing list`,
    split: (n: number) => `${count(n, "label has", "labels have")} the packing list on the next page`,
    total_differs: (n: number) => `${count(n, "order", "orders")} whose slip total differs`,
    repeats: (n: number) => `${count(n, "repeated copy", "repeated copies")} left out`,
    saved_earlier: (n: number, batches: number[]) =>
      `${count(n, "order", "orders")} already saved in batch ${listed(batches)}, left out`,
    same_orders: (n: number) => `${n} files hold the same orders`,
  } satisfies Record<SummaryKind, (n: number, batches: number[]) => string>,
  details: "Details",
  head: { pages: "Pages", order: "Order ID", what: "What" },
  // "3", "3–5".
  pages: ([first, last]: [number, number]) => (first === last ? `${first}` : `${first}–${last}`),
  // One thing wrong, in the What column.
  notRead: {
    packing_list: "Packing list, left out",
    not_a_label: "Not a label, left out",
    no_order_id: "No Order ID, left out",
    other_order: "Names another order, left out",
  } satisfies Record<PageReason, string>,
  noTrackingId: "No tracking ID read",
  courierUnknown: "Courier unknown",
  // The clues of an order no courier is named for: "the logo says J&T Express, the tracking ID fits
  // SiCepat"; one clue alone names none either.
  courierDoubt: (logo: string | null, forms: string[]) =>
    logo === null
      ? `Courier unclear: the tracking ID fits ${either(forms)}, no logo`
      : `Courier unclear: the logo says ${logo}, the tracking ID fits ${forms.length === 0 ? "no courier" : either(forms)}`,
  typed: { order_id: "Order ID typed", tracking_id: "Tracking ID typed", courier: "Courier chosen" },
  noSlip: "No packing list",
  split: "Packing list on the next page",
  noArea: "No area read",
  totalDiffers: (printed: number, sum: number) => `Slip total ${printed}, its lines add up to ${sum}`,
  repeat: "Repeated copy, left out",
  savedIn: (batch: number) => `Already saved in batch ${batch}, left out`,
  // A file's own line in the table.
  sameOrders: (names: string[]) => `Same orders as ${names.join(", ")}`,
  usedIn: (batches: number[]) => `Every order already saved in batch ${listed(batches)}`,
};
