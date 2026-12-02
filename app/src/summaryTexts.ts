// The Summary screen's texts, part of `texts` (`texts.summary`): a batch's or the date's summary,
// read in the app.

import { count } from "./count";
import type { Ledger } from "./lib/api/summary";

export const summaryTexts = {
  batch: (n: number) => `Summary · Batch ${n}`,
  day: "Day summary",
  allAccounts: "All accounts",
  account: "Account",
  save: "Save to PDF",
  saveTitle: "Save this summary as a PDF where you choose, sorted as shown",
  saving: "Saving the summary",
  saved: (file: string) => `Saved ${file}`,
  // The name the save dialog offers: `2026-10-07 Batch 2 Summary - Toko Alfa.pdf`.
  fileName: (day: string, batch: number | null, account: string | null) =>
    `${day} ${batch === null ? "Day" : `Batch ${batch}`} Summary${account === null ? "" : ` - ${account}`}.pdf`,
  back: "Back",
  loading: "Reading the summary",
  sortBy: (column: string) => `Sort by ${column.toLowerCase()}`,
  columns: {
    file: "File",
    shops: "Shops",
    pages: "Pages",
    hash: "Hash",
    number: "No.",
    items: "Items",
    orders: "Orders",
    units: "Units",
    item: "Item",
  },
  // The inputs of one batch of the day summary.
  inputsOf: (batch: number, files: number) => `Batch ${batch} · ${count(files, "file", "files")}`,
  ledger: ({ read, written, repeats, earlier }: Ledger) =>
    `${count(read, "page", "pages")} read · ${written} written · ${repeats + earlier} left out (${count(repeats, "repeat", "repeats")}, ${earlier} saved earlier)`,
};
