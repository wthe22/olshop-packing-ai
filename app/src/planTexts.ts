// The Plan screen's texts, part of `texts` (`texts.plan`): the batch's header, the groups, Save batch
// and the check before saving.

import { count } from "./count";

export const planTexts = {
  // The header around the **Sort rule** list: "Batch 3", then "257 pages · 256 labels", and "· 12 already
  // saved on this date, left out" when an earlier batch of the date saved some: they are not among the 256.
  batch: (batch: number) => `Batch ${batch}`,
  sortRule: "Sort rule",
  counts: (pages: number, labels: number, alreadySaved: number) =>
    `${count(pages, "page", "pages")} · ${count(labels, "label", "labels")}${alreadySaved > 0 ? ` · ${alreadySaved} already saved on this date, left out` : ""}`,
  // Under the header, the batch's shops by name: "3 shops: Toko Alfa · Toko Beta · Toko Gamma".
  shops: (n: number) => `${count(n, "shop", "shops")}:`,
  // The orders whose label names no shop.
  noShop: "No shop name",
  // "4 input PDFs", a fold that opens each input PDF with its shops, pages and orders, in the card the
  // Summary screen's inputs use.
  inputs: (n: number) => count(n, "input PDF", "input PDFs"),
  use: "Use",
  group: "Group",
  labels: "Labels",
  runs: "Contents",
  fileName: "File name",
  // Beside the rule's own last group with no filter; *Uncategorised* says it itself.
  rest: "(the rest)",
  // A group that takes 0 orders, in its file name's place.
  noPdf: "No PDF",
  skipped: "skipped",
  // A group PDF row's press that opens its order contents (Day screen).
  expand: "Order contents",
  // A content with no item: the orders with no packing list.
  noContents: "No packing list",
  // Beside the **Sort rule** list: the Sort rules screen on that rule.
  editRule: "Edit",
  // A new batch and an amend alike.
  save: "Save batch",
  // Its tooltip while it is grey for `duplicate`.
  saveDuplicate: "Two groups have the same file name. Rename one with Edit",
  // While *Save batch* runs — the stage and a progress bar. `saving` shows before the first `save-progress`.
  saving: "Saving",
  saveCopying: "Copying the input PDFs",
  saveWriting: (done: number, all: number) => `Writing file ${done + 1} of ${all}`,
  saveVerifying: "Checking the output PDFs",
  saveCommitting: "Saving",
  // The check before saving found something — the two lists, kept apart, with
  // *Save anyway* and *Cancel*.
  checkTitle: "The output PDFs did not pass the check",
  checkLine: "Nothing is saved yet.",
  checkErrors: (n: number) => `Errors: ${n}`,
  checkWarnings: (n: number) => `Warnings: ${n}`,
  saveAnyway: "Save anyway",
  saveCancel: "Cancel",
  amendTitle: (n: number) => `Amend batch ${n}`,
  // The second of two PDFs with the same name.
  duplicate: (code: string) => `Same name as group ${code}`,
  // The top button, on a new batch and on an amend alike (the same string, so
  // one home for it). It is not a discard: it returns to the PDF selection page the batch came
  // from — the new batch's file list, or the amend's selection page — with the files still
  // listed. Only *Cancel* on that page and an amend's *Cancel amend* discard.
  back: "Back",
  // Bottom, beside *Save batch* on an amend only. It leaves the
  // batch as it was and returns to the Day screen, and never asks (it writes nothing).
  cancelAmend: "Cancel amend",
} as const;
