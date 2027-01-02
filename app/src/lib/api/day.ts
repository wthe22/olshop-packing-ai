// Typed wrappers around the Tauri commands for the Day screen. The Rust side sends snake_case
// fields; the interfaces here match it.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { PageReason } from "./read";
import type { EarlierView } from "./batch";
import type { ContentRun } from "./summary";

export interface GroupPdfView {
  // The label group's code: the **Printed** tick names it.
  group: string;
  name: string;
  file: string;
  orders: number;
  // Its pages: those of its orders' labels.
  pages: number;
  contents: number;
  // Its order contents in printing order, each with its orders: the row's **▸**.
  runs: ContentRun[];
  // When **Print** opened its preview, "09:14"; `null` once the mark is taken back.
  sent: string | null;
  printed: boolean;
  problem: FileProblem | null;
  // The reminders of its orders, in printing order.
  reminders: PdfReminder[];
}

// A reminder whose order the group PDF holds, and the order's pages in it, counted from 1.
export interface PdfReminder {
  order_id: string;
  first_page: number;
  last_page: number;
  notes: string;
}

// What the open-time check found of an output: *Open* writes a missing one again.
export type FileProblem = "gone" | "missing" | "deleted";

// One copy left out of a batch: where it is, and why.
export type LeftOutView = {
  order_id: string;
  input: string;
  page_start: number;
  page_end: number;
} & (
  | { reason: "repeat"; kept_input: string; kept_page: number }
  | { reason: "repeat_none_kept" }
  | { reason: "saved_earlier"; batch: number }
);

// Pages of a batch's input that are in no copy.
export interface PagesLeftOutView {
  input: string;
  page_start: number;
  page_end: number;
  reason: PageReason;
}

// An account of a batch and its orders there.
export interface AccountOrders {
  account: string;
  orders: number;
}

export interface BatchView {
  batch: number;
  time: string;
  // The whole time of its newest save, which a **Revert** gives back.
  saved_at: string;
  sort_rule: string;
  files: number;
  orders: number;
  // Its accounts, most orders first.
  accounts: AccountOrders[];
  left_out: LeftOutView[];
  left_out_pages: PagesLeftOutView[];
  pdfs: GroupPdfView[];
  warnings: string[];
  // The verifier's errors: only on a batch saved anyway.
  errors: string[];
  // Its input PDFs missing from the date's input folder, which an amend cannot use, and those changed
  // since they were saved, used as they are, by file name.
  inputs_missing: string[];
  inputs_changed: string[];
  // The date folder, for *Open* and *Open folder*.
  folder: string;
}

export interface Totals {
  batches: number;
  orders: number;
}

export interface DayOverview {
  day: string;
  // Its PDFs were all deleted (archive.md): nothing that needs one is offered.
  archived: boolean;
  batches: BatchView[];
  totals: Totals;
  // A file of the date that cannot be read as written: the date is only viewed.
  damage: string | null;
  // Data of older versions in the data folder, which is not read.
  older: OlderData[];
  // The date's files changed outside the program or missing.
  files: FilesNote;
}

// The date's files changed outside the program, read as they are and only warned about, or
// missing; none once a change writes them again. `writable` false: `label-pages.csv`,
// `order-contents.csv` or `problems.toml` is missing, and every change is refused until it is back.
export interface FilesNote {
  files: { file: string; missing: boolean }[];
  // The owner answered *Read only*: nothing of the date is written until the program starts again.
  read_only: boolean;
  writable: boolean;
}

export type FilesChoice = "read_only";

export const answerFiles = (day: string, choice: FilesChoice): Promise<void> =>
  invoke({ read_only: "files_read_only" }[choice], { day });

// One older version's data as the Day screen's note names it.
export interface OlderData {
  // `v0.1` or `v0.4`.
  version: string;
  // The files and folders that show it; a folder's name ends in `\`.
  names: string[];
}

export const dayOverview = (day: string): Promise<DayOverview> =>
  invoke("day_overview", { day });

// The **Printed** tick of one group PDF: a note in `day.toml`; what failed after it was saved.
export const setPrinted = (
  day: string,
  batch: number,
  group: string,
  printed: boolean,
): Promise<string[]> => invoke("set_printed", { day, batch, group, printed });

// What *Open* on a group PDF or summary PDF did: opened the file, wrote it again first because it
// was not there, or kept nothing because the written file did not pass the check.
export type OpenResult =
  | { kind: "opened" }
  | { kind: "written_again"; after_save: string[] }
  | { kind: "not_kept"; errors: string[] };

export const openOutput = (day: string, file: string): Promise<OpenResult> =>
  invoke("open_output", { day, file });

// **Print** and *Open* in the app's viewer: the output made ready (written again when it is not
// there); the preview or the viewer is the front end's, over `outputPdf`.
export const printOutput = (day: string, file: string): Promise<OpenResult> =>
  invoke("print_output", { day, file });

// The bytes of an output that is there.
export const outputPdf = (day: string, file: string): Promise<ArrayBuffer> =>
  invoke("output_pdf", { day, file });

// An order of a group PDF, and the pages it fills there, counted from 1.
export interface PagesOf {
  order_id: string;
  // The other orders of its label; none but on the rare label of two orders.
  other_order_ids: string[];
  tracking_id: string | null;
  first_page: number;
  last_page: number;
}

// The orders of a group PDF, in the order of its pages.
export const reprintOrders = (day: string, file: string): Promise<PagesOf[]> =>
  invoke("reprint_orders", { day, file });

// A page of a group PDF that is there, drawn whole; null when it cannot be drawn.
export const reprintPage = (day: string, file: string, page: number): Promise<string | null> =>
  invoke("reprint_page", { day, file, page });

// The bytes of a PDF of `pages`, counted from 1, of a group PDF that is there: a reprint.
export const reprintPdf = (day: string, file: string, pages: number[]): Promise<ArrayBuffer> =>
  invoke("reprint_pdf", { day, file, pages });

// The *Sent* mark of a group PDF: set as its preview opens, taken back by its ✕.
export const setSent = (day: string, batch: number, group: string, sent: boolean): Promise<string[]> =>
  invoke("set_sent", { day, batch, group, sent });

// *Revert* the batch `shown`, the newest; one that is no longer the newest, or was amended since it was
// shown (by another copy of the app), is refused. A file open in a PDF viewer stops it with the file named.
// The batch's PDFs are copied into a new folder of `saveTo`, or discarded when it is `null`; the new
// folder, when there is one, and what failed after the revert was saved.
export const revertLast = (
  day: string,
  { batch, saved_at }: BatchView,
  saveTo: string | null,
): Promise<{ folder: string | null; after_save: string[] }> =>
  invoke("revert_last", { day, shown: { batch, saved_at }, saveTo });

// *Check*: the date's orders that a batch of the 7 dates before saved; nothing is kept.
export const checkDayBefore = (day: string): Promise<EarlierView[]> => invoke("check_day_before", { day });
