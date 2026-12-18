// The Plan screen's texts, part of `texts` (`texts.plan`): the batch's header, the groups, Save batch
// and the check before saving.

import { count } from "./count";

export const planTexts = {
  // The header around the **Sort rule** list: "Batch 3", then "2 files · 257 pages · 256 orders", and
  // "· 12 already saved today" when an earlier batch of the date saved some.
  batch: (batch: number) => `Batch ${batch}`,
  sortRule: "Sort rule",
  counts: (files: number, pages: number, orders: number, alreadySaved: number) =>
    `${count(files, "file", "files")} · ${count(pages, "page", "pages")} · ${count(orders, "order", "orders")}${alreadySaved > 0 ? ` · ${alreadySaved} already saved today` : ""}`,
  // Under the header, the batch's orders by shop, the most first: "3 shops: Toko Alfa 120 · Toko Beta 80".
  shops: (n: number) => `${count(n, "shop", "shops")}:`,
  shopOrders: (shop: string, orders: number) => `${shop} ${orders}`,
  // The orders whose label names no shop.
  noShop: "No shop name",
  // "4 input PDFs", a fold that opens each input PDF with its shops, pages and orders, in the card the
  // Summary screen's inputs use.
  inputs: (n: number) => count(n, "input PDF", "input PDFs"),
  use: "Use",
  group: "Group",
  orders: "Orders",
  runs: "Contents",
  fileName: "File name",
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
  editRuleTitle: "Change this sort rule's groups, filters and label order",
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
