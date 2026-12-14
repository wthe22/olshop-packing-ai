// The Plan screen's texts, part of `texts` (`texts.plan`): the batch's header, the groups, Save batch
// and the check before saving.

import { count } from "./count";

export const planTexts = {
  // The batch names the set it is packed with:
  // "Batch 3 · set default · 2 files · 257 pages · 256 orders · 0 already saved".
  // The header around the **Sort rule** list: "Batch 3", then "2 files · 257 pages · …".
  batch: (batch: number) => `Batch ${batch}`,
  sortRule: "Sort rule",
  counts: (files: number, pages: number, orders: number, alreadySaved: number) =>
    `${count(files, "file", "files")} · ${count(pages, "page", "pages")} · ${count(orders, "order", "orders")} · ${alreadySaved} already saved`,
  // Under the header, the batch's orders by shop, the most first: "3 shops: Toko Alfa 120 · Toko Beta 80".
  shops: (n: number) => `${count(n, "shop", "shops")}:`,
  shopOrders: (shop: string, orders: number) => `${shop} ${orders}`,
  // The orders whose label names no shop.
  noShop: "No shop name",
  // Opens each input PDF with its shops, pages and orders, in the card the Summary screen's inputs use.
  inputs: "Inputs ▸",
  inputsHead: "Inputs",
  // Under **Warnings ▸**, the warnings about no one file.
  otherWarnings: "Other",
  // After the header when the batch held repeats: "14 copies left out ▸".
  leftOut: (n: number) => `${count(n, "copy", "copies")} left out ▸`,
  changeRepeats: "Change",
  warnings: (n: number) => `Warnings: ${n} ▸`,
  warningsNone: "Warnings: none",
  use: "Use",
  group: "Group",
  orders: "Orders",
  runs: "Contents",
  fileName: "File name",
  rest: "(the rest)",
  // A group that takes 0 orders.
  noPdf: "0 orders — no PDF",
  skipped: "skipped for this batch",
  moveUp: "Move up",
  moveDown: "Move down",
  expand: "Label order and order contents",
  addGroup: "Add Group",
  editRule: "Edit sort rule",
  addCode: "Code",
  addName: "Name",
  addCondition: "Condition",
  addSubmit: "Add",
  addCancel: "Cancel",
  // A new batch and an amend alike.
  save: "Save batch",
  // While *Save batch* runs — the stage and a progress bar. `saving` shows before the first `save-progress`.
  saving: "Saving",
  saveCopying: "Copying inputs",
  saveWriting: (done: number, all: number) => `Writing file ${done + 1} of ${all}`,
  saveVerifying: "Verifying the outputs",
  saveCommitting: "Saving",
  // The check before saving found something — the two lists, kept apart, with
  // *Save anyway* and *Cancel — nothing is saved*.
  checkTitle: "The verifier found the outputs differ from the record.",
  checkErrors: (n: number) => `Errors: ${n}`,
  checkWarnings: (n: number) => `Warnings: ${n}`,
  saveAnyway: "Save anyway",
  saveCancel: "Cancel — nothing is saved",
  amendTitle: (n: number) => `Redo batch ${n}`,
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
