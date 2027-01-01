// The Summary screen's texts, part of `texts` (`texts.summary`): a batch's or the date's summary,
// read in the app.

import { count } from "./count";
import { formatShortDay } from "./dates";

export const summaryTexts = {
  batch: (n: number) => `Summary · Batch ${n}`,
  day: "Day summary",
  allAccounts: "All accounts",
  account: "Account",
  save: "Save to PDF",
  // The same, grey while the labels of a batch are read.
  saveWaits: "Wait until the labels are read",
  saving: "Saving the PDF",
  saved: (file: string) => `Saved ${file}`,
  // The name the save dialog offers: `2026-10-07 Batch 2 Summary - Toko Alfa.pdf`.
  fileName: (day: string, batch: number | null, account: string | null) =>
    `${day} ${batch === null ? "Day" : `Batch ${batch}`} Summary${account === null ? "" : ` - ${account}`}.pdf`,
  back: "Back",
  loading: "Reading the summary",
  // A head's tooltip: `sort` where the head names what it sorts by, `sortBy` where it does not.
  sort: "Sort",
  sortBy: (column: string) => `Sort by ${column.toLowerCase()}`,
  columns: {
    file: "File",
    shops: "Shops",
    pages: "Pages",
    leftOut: "Left out",
    total: "Total",
    hash: "Hash",
    number: "No.",
    items: "Items",
    orders: "Orders",
    // The orders that share a label with one before: 1 for a label of two.
    combined: "Combined",
    labels: "Labels",
    units: "Units",
    item: "Item",
    variant: "Variant",
    sku: "SKU",
    group: "Group",
    filter: "Filter",
    labelOrder: "Label order",
  },
  // A sort rule's group without a filter, and one without a label order of its own.
  everyOrderLeft: "Every order left",
  asRule: "As the rule",
  // The items one row a variant, or one row an item with its variants under it.
  pickViews: { variants: "Variants", items: "Items" },
  pickView: "One row for each",
  variants: (n: number) => count(n, "variant", "variants"),
  noVariant: "No variant",
  showVariants: "Show the variants",
  hideVariants: "Hide the variants",
  // The figures at the top of a summary.
  figures: {
    orders: "Orders",
    units: "Units",
    groups: "Group PDFs",
    // Over the dates with an order.
    perDay: "Average orders per packing day",
    inBatches: (n: number) => `in ${count(n, "batch", "batches")}`,
    perOrder: (units: string) => `${units} units per order`,
    busiest: (orders: string, day: string) => `Highest: ${orders} on ${formatShortDay(day)}`,
  },
  // A name's part of the orders beside its bar: `42%`, `<1%` for a part too small to show.
  share: (part: number) => (part > 0 && part < 0.005 ? "<1%" : `${Math.round(part * 100)}%`),
  // An item's units or an order content's labels as a share of all, to a tenth of a percent, a half
  // rounded up as the Stats PDF does: `12.4%`, `<0.1%` for a share too small to show.
  shareOf: (n: number, total: number) => {
    const tenths = total === 0 ? 0 : Math.round((n * 1000) / total);
    return tenths === 0 && n > 0 ? "<0.1%" : `${Math.floor(tenths / 10)}.${tenths % 10}%`;
  },
  // The mark before a warning or an error under its input.
  finding: { warning: "Warning", error: "Error" },
  // The word after a count of errors or of warnings, whose number stands in its colour.
  // Under a long opened list of a file's errors and warnings: closes it.
  hide: "Hide",
  findingWord: (n: number, error: boolean) => (error ? (n === 1 ? "error" : "errors") : n === 1 ? "warning" : "warnings"),
  // The inputs of one batch of the day summary.
  inputsOf: (batch: number, files: number) => `Batch ${batch} · ${count(files, "file", "files")}`,
};
