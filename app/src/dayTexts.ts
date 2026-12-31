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
  not_a_label: "Not part of a label",
  no_order_id: "No Order ID read",
  other_order: "Another order's page",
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
  // says so, and what is greyed says why. A date read only until the app starts again (**Read only** on
  // its files' card), or in read-only mode, has no switch: what is greyed says that instead.
  editMode: "Edit mode: read only is off",
  lockedTitle: "Read only is on. To turn it off, use the switch at the bottom of the page",
  goneLocked: "This PDF is not in the data folder. To create it again, turn off Read only with the switch at the bottom of the page",
  dateReadOnly: "This date is read only until the app starts again",
  goneReadOnly: "This PDF is not in the data folder. It cannot be created again while this date is read only",
  goneReadOnlyMode: "This PDF is not in the data folder and cannot be created again in Read-only",
  // *New batch* on a date ahead of today is muted, and asks before the batch starts.
  newBatchNotToday: "A new batch will be saved into this date, not today",
  askNotToday: (day: string, today: string): Question => ({
    title: `Are you sure? ${day} is not today.`,
    body: `Today is ${today}. This adds the new batch to a future date.`,
    bold: "future date",
    warning: true,
    ok: "Add",
  }),
  // A batch card's title, "Batch 2", and what follows it, "saved 09:12 · 2 input PDFs · 129 orders".
  batch: (n: number) => `Batch ${n}`,
  batchFacts: (time: string, files: number, orders: number) =>
    `saved ${time} · ${count(files, "input PDF", "input PDFs")} · ${count(orders, "order", "orders")}`,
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
  sent: (time: string) => `Sent ${time}`,
  unsend: "Mark as not sent",
  unsendLabel: (file: string) => `Mark as not sent: ${file}`,
  // The **Printed** tick beside *Open* on each group PDF, and Reprint's last button: what a press does. Not
  // *printed*: a PDF that is not ticked was most likely printed, only not properly.
  mark: "Mark as done",
  unmark: "Mark as not done",
  // The tick carries no word: its name for a screen reader, which reads one row's tick apart from another's.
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
  notInFolder: "This PDF is not in the data folder, so it will be created again",
  missing: "⚠ missing",
  missingTitle: "This PDF cannot be created again because one of its input PDFs is missing.",
  deleted: "PDF deleted",
  ...dayFilesTexts,
  restoreFailed: (file: string, errors: string[]) =>
    `${file} is not in the data folder and could not be created again: the new file did not pass the check. ` +
    errors.join(" "),
  daySummary: "Day summary",
  // The dialog while an output that *Open* found missing is created again.
  writingAgain: (file: string) => `Creating ${file} again`,
  // The data folder also holds data of an older version, which is not read.
  older: (version: string, names: string[]) =>
    `This folder also holds data of an older version, ${version} (${names.join(", ")}). It is not read.`,
  // The batch's stored warnings, expanding to the texts.
  warnings: (n: number) => count(n, "warning", "warnings"),
  warningsNone: "No warnings",
  // The verifier's errors of a batch saved anyway, expanding to the texts. Shown until the batch is reverted or amended.
  savedWithErrors: (n: number) => `${count(n, "error", "errors")}, saved anyway`,
  // The green line after *Save batch*, shown for a few seconds.
  saved: (n: number, pdfs: number) =>
    `Batch ${n} saved: ${count(pdfs, "group PDF", "group PDFs")}.`,
  // The same line after a revert that saved the batch's PDFs: the folder, in the date folder.
  revertSaved: (n: number, folder: string) => `Batch ${n} reverted. Its input PDFs are in ${folder}.`,
  // The title of the folder picker after *Save*.
  revertFolder: (n: number) => `Choose where to keep the input PDFs of batch ${n}`,
  loading: "Loading",
  // *Amend* and *Revert*, on the newest batch only.
  amend: "Amend",
  revert: "Revert",
  // The questions before *Revert* and *Amend*, in the owner's words: what is lost, then the question.
  // A revert keeps a copy of the batch's input PDFs in a folder the owner picks, or none.
  askRevert: (n: number): Choice => ({
    title: `Revert batch ${n}?`,
    body: "Input PDFs will be deleted from the data folder. Save a copy?",
    warning: true,
    ok: "Save",
    other: "Discard",
  }),
  askAmend: (n: number): Question => ({
    title: `Amend batch ${n}?`,
    body: "Editing the current batch will create new labels. The current labels will be lost. Continue?",
    ok: "Amend",
  }),
  // While *Amend* reads the batch's own label files again (the
  // `read-progress` event), shown with a progress bar before the Plan screen opens. No page is counted
  // until the first one is read.
  amendReading: (page: number, pages: number) =>
    `Reading the batch's labels${pages > 0 ? `: page ${page} of ${pages}` : ""}`,
  // Changing the day while a draft is open asks first; the batch being
  // prepared is thrown away. (The Plan screen's top *Back* never asks.)
  askDiscardDraft: {
    title: "Discard the batch being prepared?",
    body: "It is not saved yet and will be lost. Saved batches stay as they are.",
    warning: true,
    ok: "Discard",
  },
} as const;
