// The texts of the Cleanup page (archive.md): its table, its two buttons and their question, the
// progress, and the marks of a date whose PDFs were deleted on the panel, the Day screen and Search;
// part of `texts` (`texts.archive`).

import type { Question } from "./lib/confirm.svelte";
import { count } from "./count";
import { formatDay, type DateSpans } from "./dates";

// What a cleanup deletes: every PDF of a date, or its output PDFs only.
export type Deletes = "all" | "outputs";

export const archiveTexts = {
  title: "Cleanup",
  // The foot's two buttons.
  deleteOutputs: "Delete Output PDFs",
  deleteAll: "Delete All PDFs",
  // The tooltip of a date whose PDFs were all deleted, on the panel and in Search.
  archivedRow: "All PDFs of this date were deleted",
  // Under the Day screen's title.
  dayLine: "All PDFs of this date were deleted. Its orders stay in Search and the summaries.",
  // The dialog line while more than one date is cleaned up, also at start:
  // "Deleting output PDFs: date 2 of 3 (Thu, 24 Dec 2026)".
  progress: (what: Deletes, date: string, number: number, of: number) =>
    `Deleting ${what === "all" ? "" : "output "}PDFs: date ${number} of ${of} (${formatDay(date)})`,

  // "Delete output PDFs of 3 dates?", the dates, "78 PDFs, 42 MB", what still works and what no
  // longer does.
  ask: (what: Deletes, dates: number, range: string, pdfs: number, size: string): Question => ({
    title: `${what === "all" ? "Permanently delete all" : "Delete output"} PDFs of ${count(dates, "date", "dates")}?`,
    facts: [range, `${count(pdfs, "PDF", "PDFs")}, ${size}`],
    body:
      what === "all"
        ? "All PDFs will be deleted. Order data and summary will stay. If the data contains errors, it can no longer be fixed automatically. Continue?"
        : "Output PDFs will be deleted. They will be created again when you open or print them. Continue?",
    warning: true,
    ok: "Delete",
  }),
  // PDFs Windows refused to delete, also at start and from Settings. A date whose input PDFs are gone
  // has no tick any more, so after **Delete All PDFs** the way is the date's folder.
  left: (what: Deletes, pdfs: { date: string; file: string }[]) => {
    if (pdfs.length === 1) {
      const [{ date, file }] = pdfs;
      const where = what === "all" ? "in the date's folder" : "in Cleanup";
      return `${file} of ${formatDay(date)} was not deleted because it is open in another program. Close it, then delete it ${where}.`;
    }
    const files = pdfs.map(({ date, file }) => `${file} (${formatDay(date)})`).join(", ");
    const where = what === "all" ? "in the folder of each date" : "in Cleanup";
    return `These PDFs were not deleted because they are open in another program: ${files}. Close them, then delete them ${where}.`;
  },

  dates: "Dates",
  // At the right of the Dates head: "3.2 GB in total".
  total: (size: string) => `${size} in total`,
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
  // The names of the tick boxes for a screen reader.
  tickDate: (date: string) => `Select ${formatDay(date)}`,
  tickMonth: (month: string) => `Select the dates of ${month} that have PDFs`,
  // The tooltip of a month's tick box.
  tickMonthTitle: "Select all",
  untickMonthTitle: "Unselect all",
  // The foot: "1 date selected · 26 Nov 2026 · 58 MB of PDFs"; with too many spans to name,
  // `between` counts the dates from the first to the last:
  // "2 Sep – 26 Nov 2026: 40 of 58 dates selected · 2.1 GB of PDFs".
  foot: (dates: number, { range, between }: DateSpans, size: string) =>
    between === null
      ? `${count(dates, "date", "dates")} selected · ${range} · ${size} of PDFs`
      : `${range}: ${dates} of ${between} dates selected · ${size} of PDFs`,
  // Why the foot's buttons are greyed.
  noneSelected: "Select a date first",
  noOutputs: "No output PDFs to delete",

  // Settings › Data: "Delete output PDFs of dates older than [31] days", and under it when that
  // happens and what stays.
  olderThan: "Delete output PDFs of dates older than",
  days: "days",
  autoHint:
    "When enabled, old output PDFs are deleted each time the app starts. They will be created again when you open or print them.",
  off: "Disabled",
  on: "Enabled",
  // Before the reason, where the number could not be written.
  notSaved: (reason: string) => `The setting was not saved. ${reason}`,
} as const;
