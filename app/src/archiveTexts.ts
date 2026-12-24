// The texts of the Cleanup page (archive.md): its table, its two buttons and their question, the
// progress, and the marks of a date whose PDFs were deleted on the panel, the Day screen and Search;
// part of `texts` (`texts.archive`).

import type { Question } from "./lib/confirm.svelte";
import { count } from "./count";

// What a cleanup deletes: every PDF of a date, or its output PDFs only.
export type Deletes = "all" | "outputs";

export const archiveTexts = {
  title: "Cleanup",
  // The foot's two buttons.
  deleteOutputs: "Delete Output PDFs",
  deleteAll: "Delete All PDFs",
  // The tooltip of a date whose PDFs were all deleted, on the panel and in Search.
  archivedRow: "All PDFs deleted",
  // Under the Day screen's title.
  dayLine: "All PDFs of this date were deleted. Its orders stay in Search and the summaries.",
  // The dialog line while more than one date is cleaned up.
  progress: (date: string, number: number, of: number) => `Deleting PDFs: ${date}, ${number} of ${of}`,

  // "Permanently delete all PDFs of 3 dates?", the dates, "78 PDFs, 42 MB", what still works and
  // what no longer does.
  ask: (what: Deletes, dates: number, range: string, pdfs: number, size: string): Question => ({
    title: `Permanently delete ${what === "all" ? "all" : "output"} PDFs of ${count(dates, "date", "dates")}?`,
    facts: [range, `${count(pdfs, "PDF", "PDFs")}, ${size}`],
    body:
      what === "all"
        ? "The orders stay: Search finds them, and Summary and Day summary count them."
        : "The input PDFs and the orders stay: Search, Summary, Amend and Check data still work.",
    note:
      what === "all"
        ? "Note: their PDFs can never be made again: no Open, Print, Amend, Revert or Check data for these dates."
        : "Note: Open and Print make an output PDF again from its input PDFs.",
    warning: true,
    ok: "Delete",
  }),
  // PDFs Windows refused to delete.
  left: (files: string[]) =>
    `Not deleted, open in another program: ${files.join(", ")}. Close them and delete again.`,

  dates: "Dates",
  // At the right of the Dates head: "3.2 GB in all".
  total: (size: string) => `${size} in all`,
  // While the page reads each date's files, before it shows.
  reading: "Reading dates",
  readingOf: (done: number, all: number) => `Reading dates: ${done} of ${all}`,
  dateHead: "Date",
  ordersHead: "Orders",
  // The sizes: the input and the output PDFs, each with its count under it, the data files, every
  // other file and the whole folder.
  inputsHead: "Inputs",
  outputsHead: "Outputs",
  dataHead: "Data",
  otherHead: "Other",
  totalHead: "Total",
  pdfCount: (pdfs: number) => count(pdfs, "PDF", "PDFs"),
  // A date whose PDFs were all deleted, and one whose output PDFs were.
  archived: "All PDFs deleted",
  outputsRemoved: "Output PDFs deleted",
  tickDate: (date: string) => `Tick ${date}`,
  tickMonth: (month: string) => `Tick the dates of ${month} that hold PDFs`,
  // The foot: "1 date ticked · 26 Nov 2026 · 58 MB of PDFs".
  foot: (dates: number, range: string, size: string) =>
    `${count(dates, "date", "dates")} ticked · ${range} · ${size} of PDFs`,

  // Settings › Data: "Delete output PDFs of dates older than [31] days", and under it when that
  // happens and what stays.
  olderThan: "Delete output PDFs of dates older than",
  days: "days",
  autoHint: "Done each time Packing starts. The input PDFs and the orders stay: Open and Print make an output PDF again.",
  off: "Off",
  on: "On",
} as const;
