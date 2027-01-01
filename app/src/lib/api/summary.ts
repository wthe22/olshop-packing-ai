import { invoke } from "@tauri-apps/api/core";

// A summary as the PDF prints it, part by part (the back end's `SummaryView`).
export interface SummaryView {
  // `Summary · All accounts · 2026-10-07 · batch 2`.
  title: string;
  // `129 orders · 141 units · 2 groups`.
  counts: string;
  // The same counts as numbers, for the figures at the top.
  totals: Totals;
  parts: SummaryPart[];
  // Each item's units and each order content's labels shown with their share of all: on the summary
  // of several dates.
  shares: boolean;
}

// A summary's orders and units, and the batches and group PDFs that hold them (none counted on a
// summary of several dates).
export interface Totals {
  orders: number;
  units: number;
  batches: number;
  groups: number;
}

// A date's orders, units and batches on a summary of several dates; `date` as `2026-10-07`.
export interface DayRow {
  date: string;
  orders: number;
  units: number;
  batches: number;
}

// A number and the word it counts.
export interface Count {
  n: number;
  one: string;
  many: string;
}

// One ruled row: a bold key at the left, the text and up to two counts.
export interface FactRow {
  key: string | null;
  text: string;
  bold: boolean;
  counts: [Count | null, Count | null];
}

// One order content: its number, its items and its labels.
export interface ContentRow {
  number: string;
  items: ItemLine[];
  labels: number;
}

// One item of an order content: its name up to the first `|`, its variant (empty for none), its
// quantity and its Seller SKU, none when the label prints none.
export interface ItemLine {
  name: string;
  variant: string;
  quantity: number;
  sku: string | null;
}

// An order content of a group PDF and how many orders in a row carry it; no items: the orders with no
// packing list.
export interface ContentRun {
  items: ItemLine[];
  orders: number;
}

// The units of one item to take from stock: its name up to the first `|`, its variant, empty for
// none, and its Seller SKU.
export interface Pick {
  units: number;
  name: string;
  variant: string;
  sku: string | null;
}

// A label PDF as the batch read it, with the shops its orders name (none: no sender on them), the
// orders written from it and how many of them are combined into another's label, its pages left out, and
// the warnings and errors that name it.
export interface InputFile {
  name: string;
  pages: number;
  hash: string;
  shops: string[];
  orders: number;
  // The orders that share a label with one before: 1 for a label of two.
  combined: number;
  // Its pages in no written copy.
  left_out: number;
  warnings: string[];
  errors: string[];
}

// Where a batch's pages went: every page read is written or left out.
export interface Ledger {
  read: number;
  written: number;
  repeats: number;
  earlier: number;
  // Pages that could not be read as labels.
  unread: number;
}

// A batch's label PDFs and its ledger; `batch` is named on the day summary only.
export interface BatchInputs {
  batch: number | null;
  files: InputFile[];
  ledger: Ledger;
}

// A group of a batch's sort rule: its filter (none: it takes every order left) and the order of its
// own labels in words (none: the rule's).
export interface RuleGroup {
  code: string;
  name: string;
  filter: string | null;
  label_order: string | null;
}

export type SummaryPart =
  | { kind: "facts"; heading: string; right: string | null; rows: FactRow[] }
  // The batch's sort rule: `label_order` is the line under its head, `Labels: Read order`.
  | { kind: "rule"; heading: string; label_order: string; groups: RuleGroup[] }
  // Names with their counts that stand beside each other: the accounts, the couriers.
  | { kind: "counts"; heading: string; right: string | null; rows: FactRow[] }
  | { kind: "days"; heading: string; rows: DayRow[] }
  | { kind: "inputs"; heading: string; batches: BatchInputs[] }
  // `label_order`: the line under a batch's group, `Labels: Read order`; null for a date's contents.
  | { kind: "contents"; heading: string; right: string; label_order: string | null; rows: ContentRow[] }
  | { kind: "picks"; heading: string; rows: Pick[] };

export type Direction = "ascending" | "descending";
export type PickKey = "units" | "item";
export type ContentKey = "number" | "items" | "labels";

export interface Sort<K> {
  key: K;
  direction: Direction;
}

// The order of the picks and of the order contents, which the saved PDF follows too.
export interface SummaryOrder {
  picks: Sort<PickKey>;
  contents: Sort<ContentKey>;
}

// The PDF's own order: the picks by item, the contents by number.
export const PDF_ORDER: SummaryOrder = {
  picks: { key: "item", direction: "ascending" },
  contents: { key: "number", direction: "ascending" },
};

// The sort after a click on the head of `key`: the same key turns around; another starts most
// first for a count and A to Z, or 1 up, otherwise.
export function nextSort<K extends string>(sort: Sort<K>, key: K, counts: K[]): Sort<K> {
  if (sort.key === key) {
    return { key, direction: sort.direction === "ascending" ? "descending" : "ascending" };
  }
  return { key, direction: counts.includes(key) ? "descending" : "ascending" };
}

// The summary of `batch`, or of the date when `null`, of every account or of `account`, in
// `order`. Nothing is written, so it is read in read-only mode and on an archived date too.
export const summaryView = (
  day: string,
  batch: number | null,
  account: string | null,
  order: SummaryOrder,
): Promise<SummaryView> => invoke("summary_view", { day, summary: { batch, account, order } });

// **Save to PDF**: that summary saved at `path`, never in the data folder; the verifier's findings
// on a batch's summary come back when nothing was kept (none: saved).
export const saveSummaryPdf = (
  day: string,
  batch: number | null,
  account: string | null,
  order: SummaryOrder,
  path: string,
): Promise<string[]> =>
  invoke("save_summary_pdf", { day, summary: { batch, account, order }, path });
