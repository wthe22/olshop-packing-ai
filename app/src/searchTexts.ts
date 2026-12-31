// The Search screen's texts, part of `texts` (`texts.search`).

import type { Job } from "./lib/search.svelte";
import { count } from "./count";

export const searchTexts = {
  title: "Search",
  // The line above the rows once every date is read, "N orders in M batches"; while more dates are
  // to be read, "100+ orders found", or "1 order found so far"; after **Cancel**, what was found
  // until then.
  summary: (orders: number, batches: number) =>
    `${count(orders, "order", "orders")} in ${count(batches, "batch", "batches")}`,
  foundSoFar: (orders: number) =>
    orders === 1 ? "1 order found so far" : `${orders.toLocaleString("en-US")}+ orders found`,
  cancelledAfter: (orders: number) => `Search cancelled: ${count(orders, "order", "orders")} found`,
  // The dates searched: the date the Day screen shows (the default), ranges that end today, a range
  // of the owner's own, or every date. The range's two dates show beside each choice but *All dates*.
  dates: "Dates",
  ranges: {
    viewed: "Viewed day",
    today: "Today",
    yesterday: "Yesterday",
    week: "Last 7 days",
    month: "Last 30 days",
    custom: "Custom range",
    all: "All dates",
  },
  rangeTo: "to",
  rangeFrom: "First date",
  rangeUntil: "Last date",
  search: "Search",
  reset: "Reset",
  // Why **Reset** and **Export** are grey.
  notWhile: {
    search: "Not available while searching",
    more: "Not available while searching",
    export: "Not available while exporting",
  } satisfies Record<Job, string>,
  // Running work and how far it has come: the dates read by the search (at the top, or under the
  // cards for the next page) or by the export.
  cancel: "Cancel",
  working: {
    search: "Searching",
    more: "Searching",
    export: "Exporting",
  } satisfies Record<Job, string>,
  progress: (stage: Job, done: number, all: number): string =>
    all === 0
      ? searchTexts.working[stage]
      : `${searchTexts.working[stage]}: ${done} of ${count(all, "date", "dates")}`,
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
  // The tooltip of the *Saved* head: the order a click brings.
  oldestFirst: "Sort oldest first",
  newestFirst: "Sort newest first",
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
  // The mark on the older copy of an order a newer batch of its date saved again, its shipping
  // changed.
  savedAgain: (batch: number) => `Saved again in batch ${batch}`,
  // A card's **Open**, named for its group PDF.
  open: "Open",
  // Its group PDF was removed (Archive's *Output PDFs only*): its label PDF is shown.
  openInput: "Open the input PDF. The output PDF was deleted",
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
} as const;
