// The Day screen's texts, part of `texts` (`texts.day`): the date's title and counts, the batch and
// reprint cards, Amend and Revert and their questions.

import type { Choice, Question } from "./lib/confirm.svelte";
import { count } from "./count";
import { formatShortDay } from "./dates";
import { dayFilesTexts } from "./dayFilesTexts";
import type { PageReason } from "./lib/api/read";

// Why pages are in no copy, after their place on a Day card.
const pageReasons: Record<PageReason, string> = {
  packing_list: "packing list",
  not_a_label: "not a label",
  no_order_id: "no Order ID read",
  other_order: "names another order",
};

export const dayTexts = {
  // A group row's **▸**: the orders of one order content.
  runOrders: (n: number) => count(n, "order", "orders"),
  // The title is the date, "Wed, 7 Oct 2026", marked *today* when it is; its counts stand beside
  // it, "2 batches  729 orders  5 group PDFs  1 reprint"; a day with no reprint shows no count of them.
  today: "today",
  // The batch flow's title on a date that is not today, which the batch is saved into.
  notToday: "not today",
  stats: (batches: number, orders: number, pdfs: number, reprints: number) =>
    [
      { n: batches, word: batches === 1 ? "batch" : "batches" },
      { n: orders, word: orders === 1 ? "order" : "orders" },
      { n: pdfs, word: pdfs === 1 ? "group PDF" : "group PDFs" },
      { n: reprints, word: reprints === 1 ? "reprint" : "reprints" },
    ].filter((stat, i) => i < 3 || stat.n > 0),
  nothing: "Nothing saved on this date yet.",
  newBatch: "+ New batch",
  // *New batch* on a date that is not today is muted, and asks before the batch starts.
  newBatchNotToday: (day: string) => `${day} is not today: a new batch is saved into ${day}`,
  askNotToday: (day: string, today: string, past: boolean): Question => ({
    title: `Add a new batch to ${day}?`,
    body: `Today is ${today}. This adds the new batch to a ${past ? "past" : "future"} day, not to today.`,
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
  // A batch's copies and pages left out (repeats, orders saved earlier, pages in no copy),
  // expanding to one line each. Each fold of the card's foot is its count, then what it counts.
  leftOut: (n: number) => `${n} left out`,
  // "580000000000000042 · labels_3.pdf p. 12–13 · repeat in this batch: the copy in labels_1.pdf p. 4 stays".
  leftOutRepeat: (order: string, where: string, keptInput: string, keptPage: number) =>
    `${order} · ${where} · repeat in this batch: the copy in ${keptInput} p. ${keptPage} stays`,
  leftOutNone: (order: string, where: string) => `${order} · ${where} · repeat in this batch: every copy left out`,
  leftOutSaved: (order: string, where: string, batch: number) =>
    `${order} · ${where} · saved earlier in batch ${batch}`,
  // "labels_3.pdf p. 1 · not a label": pages in no copy.
  leftOutPages: (where: string, reason: PageReason) => `${where} · ${pageReasons[reason]}`,
  // "labels_3.pdf p. 12–13".
  pages: (input: string, start: number, end: number) =>
    start === end ? `${input} p. ${start}` : `${input} p. ${start}–${end}`,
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
  // The Reprints card: "Reprints · 2 files · 5 orders", then one row per reprint,
  // "R1   made 09:40   3 orders", and its orders under *Orders ▸*.
  reprints: (files: number, orders: number) =>
    `Reprints · ${count(files, "file", "files")} · ${count(orders, "order", "orders")}`,
  reprintCode: (n: number) => `R${n}`,
  reprintMade: (time: string) => `made ${time}`,
  reprintOrders: "Orders",
  // An order of a reprint whose batch was reverted since: only its Order ID is left.
  notSaved: "no longer saved",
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
    ok: "Save",
    other: "Discard",
  }),
  askAmend: (n: number, rule: string): Question => ({
    title: `Redo batch ${n}?`,
    body: `Its labels are read again with the sort rule ${rule}. After saving, print its PDFs again.`,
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
    ok: "Discard",
  },
} as const;
