// The Day screen's texts, part of `texts` (`texts.day`): the date's title and counts, the batch
// cards, Amend and Revert and their questions.

import type { Choice, Question } from "./lib/confirm.svelte";
import { count } from "./count";
import { formatShortDay } from "./dates";
import { dayFilesTexts } from "./dayFilesTexts";
import type { PageReason } from "./lib/api/read";

// Why pages are in no copy, beside them on a Day card, each said plainly.
const pageReasons: Record<PageReason, string> = {
  packing_list: "Packing list, not a label",
  not_a_label: "Not a label or part of one",
  no_order_id: "No Order ID read",
  other_order: "Names another order than its label",
};

export const dayTexts = {
  // The title is the date, "Wed, 7 Oct 2026", with a chip that says how far from today it is, `days` before
  // (negative) or after; its counts stand beside it, "2 batches  729 orders".
  fromToday: (days: number) => {
    if (days === 0) return "today";
    if (days === -1) return "yesterday";
    if (days === 1) return "tomorrow";
    return days < 0 ? `${-days} days ago` : `in ${days} days`;
  },
  stats: (batches: number, orders: number) => [
    { n: batches, word: batches === 1 ? "batch" : "batches" },
    { n: orders, word: orders === 1 ? "order" : "orders" },
  ],
  nothing: "Nothing saved on this date yet.",
  newBatch: "+ New batch",
  // A past date opens read only (`texts.day.readOnly` beside its switch): with the switch off its line
  // says so, and what is greyed says why.
  editMode: "Edit mode: read only is off",
  lockedTitle: "Read only is on: its switch is at the bottom of the page",
  goneLocked: (file: string) => `${file} is not in the folder: turn Read only off to make it again.`,
  // *New batch* on a date ahead of today is muted, and asks before the batch starts.
  newBatchNotToday: (day: string) => `${day} is not today: a new batch is saved into ${day}`,
  askNotToday: (day: string, today: string): Question => ({
    title: `Are you sure? ${day} is not today.`,
    body: `Today is ${today}. This adds the new batch to a future date.`,
    bold: "future date",
    warning: true,
    ok: "Add",
  }),
  // A batch card's title, "Batch 2", and what follows it, "saved 09:12 · 2 files · 129 orders".
  batch: (n: number) => `Batch ${n}`,
  batchFacts: (time: string, files: number, orders: number) =>
    `saved ${time} · ${count(files, "file", "files")} · ${count(orders, "order", "orders")}`,
  // How many accounts the batch's orders are of: "3 accounts".
  batchAccounts: (n: number) => count(n, "account", "accounts"),
  open: "Open",
  // *Open* shows an output in the app's viewer, titled by its date and file; the viewer's
  // **Open with default app** sends it to the PC's PDF viewer, in the owner's words.
  viewerTitle: (day: string, file: string) => `${formatShortDay(day)} · ${file}`,
  openOutside: "Open with default app",
  // **Print** opens the print preview over the app; a group PDF is then marked *Sent 09:14*,
  // whose ✕ takes the mark back when the print was cancelled or failed.
  print: "Print",
  printTitle: (file: string) => `Print ${file}`,
  sent: (time: string) => `Sent ${time}`,
  unsend: (file: string) => `Not sent: take back the Sent mark of ${file}`,
  // The **Printed** tick beside *Open* on each group PDF. The tick carries no word, so this is
  // its accessible name and tooltip; it names the file, so a screen reader reads one row's tick
  // apart from another's.
  printedLabel: (file: string) => `Printed ${file}`,
  openFolder: "Open folder",
  // A batch's *Summary* and *Day summary* open the Summary screen.
  summary: "Summary",
  // The words of a card's counts, each count in a column of its own after its number: a group
  // PDF's orders and their order contents ("88 orders  3 contents").
  orderWord: (n: number) => (n === 1 ? "order" : "orders"),
  contentWord: (n: number) => (n === 1 ? "content" : "contents"),
  // A batch's copies and pages left out are worded as on New batch and the Plan screen
  // (`texts.repeats`); why pages are in no copy.
  pageReason: (reason: PageReason) => pageReasons[reason],
  // The small heads over a card's open lists, so two lists open one under the other stay apart.
  leftOutHead: "Left out of the output PDFs",
  errorsHead: "Errors the check before saving found",
  warningsHead: "Warnings",
  // An output PDF not in the folder: the tooltip of its greyed **Print** and **Open**, which make it
  // again; the mark, and its tooltip, when an input PDF it is made from is gone too; and the mark on
  // a date whose PDFs were deleted.
  notInFolder: (file: string) => `${file} is not in the folder: Open and Print make it again.`,
  missing: "⚠ missing",
  missingTitle: (file: string) =>
    `${file} is missing, and an input PDF it is made from is gone too: it cannot be made again.`,
  deleted: "PDF deleted",
  ...dayFilesTexts,
  restoreFailed: (file: string, errors: string[]) =>
    `${file} was not restored: the written file did not pass the check. ${errors.join(" ")}`,
  daySummary: "Day summary",
  // The dialog while an output that *Open* found missing is written again.
  writingAgain: (file: string) => `Writing ${file} again`,
  // The data folder also holds data of an older version, which is not read.
  older: (version: string, names: string[]) =>
    `This folder also holds data of Packing ${version} (${names.join(", ")}). It is not read.`,
  // The batch's stored warnings, expanding to the texts.
  warnings: (n: number) => count(n, "warning", "warnings"),
  warningsNone: "No warnings",
  // The verifier's errors of a batch saved anyway, expanding to the texts. Shown until the batch is reverted or amended.
  savedWithErrors: (n: number) => `${count(n, "error", "errors")}, saved anyway`,
  // The green line after *Save batch*, shown for a few seconds.
  saved: (n: number, pdfs: number) =>
    `Batch ${n} saved: ${count(pdfs, "group PDF", "group PDFs")}.`,
  // The same line after a revert that saved the batch's PDFs: the folder, in the date folder.
  revertSaved: (n: number, folder: string) => `Batch ${n} undone. Its input PDFs are in ${folder}.`,
  // The title of the folder picker after *Save*.
  revertFolder: (n: number) => `Choose where to keep the input PDFs of batch ${n}`,
  loading: "Loading",
  // *Amend* and *Revert*, on the newest batch only.
  amend: "Amend",
  revert: "Revert",
  // The questions before *Revert* and *Amend*. A revert keeps a copy of the batch's label PDFs in a
  // folder the owner picks, or none. An amend redoes the batch with its sort rule, so the
  // question names it.
  askRevert: (n: number, pdfs: number): Choice => ({
    title: `Undo batch ${n}?`,
    body: `Its ${count(pdfs, "group PDF", "group PDFs")} are removed. Save asks for a folder to copy its input PDFs into; Discard keeps no copy. Throw away its printed labels.`,
    warning: true,
    ok: "Save",
    other: "Discard",
  }),
  askAmend: (n: number, rule: string): Question => ({
    title: `Redo batch ${n}?`,
    body: `Its labels are read again with the sort rule ${rule}. After saving, throw away its printed labels and print its PDFs again.`,
    ok: "Redo",
  }),
  // While *Amend* reads the batch's own label files again (the
  // `read-progress` event), shown with a progress bar before the Plan screen opens.
  amendReading: (page: number, pages: number) =>
    `Reading the batch's labels: page ${page} of ${pages}`,
  // Changing the day while a draft is open asks first; the batch being
  // prepared is thrown away. (The Plan screen's top *Back* never asks.)
  askDiscardDraft: {
    title: "Discard the batch being prepared?",
    body: "It is not saved yet and will be lost.",
    warning: true,
    ok: "Discard",
  },
} as const;
