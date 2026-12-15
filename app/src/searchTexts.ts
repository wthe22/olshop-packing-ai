// The Search screen's texts, part of `texts` (`texts.search`).

import type { Question } from "./lib/confirm.svelte";
import type { Job } from "./lib/search.svelte";
import { count } from "./count";

export const searchTexts = {
  title: "Search",
  // The line above the rows once every date is read, "N orders in M batches"; while more dates are
  // to be read, "100+ orders found"; after **Cancel**, what was found until then.
  summary: (orders: number, batches: number) =>
    `${count(orders, "order", "orders")} in ${count(batches, "batch", "batches")}`,
  foundSoFar: (orders: number) => `${orders.toLocaleString("en-US")}+ orders found`,
  cancelledAfter: (orders: number) => `Search cancelled: ${count(orders, "order", "orders")} found`,
  // The dates searched: the date the Day screen shows (the default), ranges that end today, a range
  // of the owner's own, or every date. The range's two dates show beside each choice but *All days*.
  dates: "Dates",
  ranges: {
    viewed: "Viewed day",
    today: "Today",
    yesterday: "Yesterday",
    week: "Last 7 days",
    month: "Last 30 days",
    custom: "Custom range",
    all: "All days",
  },
  rangeTo: "to",
  rangeFrom: "First date",
  rangeUntil: "Last date",
  search: "Search",
  reset: "Reset",
  resetTitle: "Empty the boxes and set the dates back to the last 7 days",
  // Running work and how far it has come: the dates read by the search (at the top, or under the
  // cards for the next page), the export, Select all's count, or the reprint's gathering of every
  // order.
  cancel: "Cancel",
  working: {
    search: "Searching",
    more: "Searching",
    export: "Exporting",
    count: "Counting the orders",
    reprint: "Writing the reprint",
  } satisfies Record<Job, string>,
  progress: (stage: Job, done: number, all: number): string =>
    stage === "reprint"
      ? done === all
        ? "Writing the reprint"
        : `Gathering the orders: date ${done} of ${all}`
      : all === 0
        ? searchTexts.working[stage]
        : `${searchTexts.working[stage]}: date ${done} of ${all}`,
  // One line of an order's items, "name × quantity".
  item: (name: string, quantity: number) => `${name} ×${quantity}`,
  noMatch: "No saved order matches.",
  // **Export**: the results as a CSV file, in the order shown.
  export: "Export",
  exportTitle: "Save these orders as a CSV file, one line per item",
  exportName: (today: string) => `Search ${today}.csv`,
  exported: (file: string) => `Exported to ${file}`,
  // The heads over the cards' columns: the shop and the Order ID, the courier and the tracking ID,
  // the batch's date and save time, the batch and group the label is in.
  columns: {
    order: "Order",
    tracking: "Tracking",
    saved: "Saved",
    label: "Label",
  },
  // The tooltip of the *Saved* head: the order shown, and that a click turns it.
  oldestFirst: "Oldest first; click for newest first",
  newestFirst: "Newest first; click for oldest first",
  // At the foot of a card's items.
  total: "Total",
  // In place of the tracking ID of a label that printed none.
  noTracking: "no tracking ID",
  // The courier of an order whose label named none.
  noCourier: "Unknown",
  // The pages an order fills in its group PDF: "page 14", or "pages 14–15" for a label with a
  // second page.
  pages: (first: number, last: number) =>
    first === last ? `page ${first}` : `pages ${first}–${last}`,
  // The tick in the heads' row: ticks every order the filter found, or none.
  selectAll: "Select all",
  tick: (order: string) => `Reprint ${order}`,
  // An order printed again before, and its tooltip, one line per reprint.
  reprinted: (n: number) => (n === 1 ? "Reprinted" : `Reprinted ${n}×`),
  reprintOn: (n: number, day: string) => `Reprint ${n} on ${day}`,
  // An order a newer batch of its date saved again, its shipping changed: this copy is not printed.
  savedAgain: (batch: number) => `Saved again in batch ${batch}`,
  // The reprint bar at the foot of the screen: "2 of 40 selected", "2 of 200+ selected" while more
  // dates are to be read, and under Select all until they are, "All selected" or "All but 2 selected".
  selected: (n: number, all: number, finished: boolean) =>
    `${n.toLocaleString("en-US")} of ${all.toLocaleString("en-US")}${finished ? "" : "+"} selected`,
  allSelected: (unticked: number) =>
    unticked === 0 ? "All selected" : `All but ${unticked.toLocaleString("en-US")} selected`,
  clear: "Clear",
  reprintedBefore: (n: number) => `${n} of them ${n === 1 ? "was" : "were"} reprinted before`,
  // Asked before printing again an order that was reprinted before.
  askAgain: (before: number, all: number): Question => ({
    title: `Reprint ${count(all, "order", "orders")}?`,
    body:
      all === 1
        ? "It was reprinted before."
        : `${before} of them ${before === 1 ? "was" : "were"} reprinted before.`,
    ok: "Reprint",
  }),
  // Asked before a reprint of every order found, with their number counted over every date.
  askAll: (all: number, before: number): Question => ({
    title: `Reprint ${count(all, "order", "orders")}?`,
    body:
      before === 0
        ? "Every order found is printed again."
        : `Every order found is printed again; ${before} of them ${before === 1 ? "was" : "were"} reprinted before.`,
    ok: "Reprint",
  }),
  // A card's **Open**, named for its group PDF.
  open: "Open",
  openFile: (file: string) => `Open ${file}`,
  // Its group PDF was removed (Archive's *Output PDFs only*): its label PDF is shown.
  openInput: (file: string) => `Open ${file}: the input PDF, as the group PDF was deleted`,
  // The bar under a card's items that opens its details, and the details' heads.
  trace: "Details",
  details: {
    address: "Address",
    shipBy: "Ship by",
    weight: "Weight",
    account: "Account",
    input: "Input file",
    group: "Group",
  },
  // The input's short hash, named by its algorithm: "SHA256: e731bbe96035".
  hash: (hash: string) => `SHA256: ${hash}`,
  // "1,250 g".
  grams: (grams: number) => `${grams.toLocaleString("en-US")} g`,
  // An order saved before the area or the weight was read, its data folder not updated since.
  batch: (n: number) => `Batch ${n}`,
  reprint: "Reprint",
  // "Reprint 1 written: 2 orders, 2 pages."
  made: (n: number, orders: number) => `Reprint ${n} written: ${count(orders, "order", "orders")}.`,
  notKept: "The reprint was not kept: the written file did not match its sources.",
} as const;
