// A read's Warnings card in words: a line for each kind counted, and the Details table's rows of
// each file. Pure, so the words are tested without a window.

import type { FileReport, ReportView, SummaryLine, What } from "./api/read";
import { texts } from "../texts";

const words = texts.report;

export const summaryText = (line: SummaryLine): string => words.summary[line.kind](line.count, line.batches);

export function whatText(what: What): string {
  switch (what.kind) {
    case "not_read":
      return words.notRead[what.reason];
    case "no_tracking_id":
      return words.noTrackingId;
    case "courier_unknown":
      return words.courierUnknown;
    case "courier_doubt":
      return words.courierDoubt(what.logo, what.forms);
    case "typed":
      return words.typed[what.field];
    case "no_slip":
      return words.noSlip;
    case "split":
      return words.split;
    case "no_area":
      return words.noArea;
    case "total_differs":
      return words.totalDiffers(what.printed, what.sum);
    case "repeat":
      return words.repeat;
    case "saved_in":
      return words.savedIn(what.batch);
  }
}

// One row of the Details table: its pages, its Order ID (empty for pages left out), and each thing
// wrong with it, a line each.
export interface DetailRow {
  pages: string;
  order: string;
  what: string[];
}

// A file of the Details table: its name, its own lines, and its rows; only the files the read
// found something in.
export interface DetailFile {
  path: string;
  name: string;
  lines: string[];
  rows: DetailRow[];
}

function detailFile(file: FileReport): DetailFile {
  const lines: string[] = [];
  if (file.same_orders_as.length > 0) lines.push(words.sameOrders(file.same_orders_as));
  if (file.used_in.length > 0) lines.push(words.usedIn(file.used_in));
  return {
    path: file.path,
    name: file.name,
    lines,
    rows: file.rows.map((row) => ({
      pages: words.pages(row.pages),
      order: row.order_id ?? "",
      what: row.what.map(whatText),
    })),
  };
}

export function detailFiles(report: ReportView): DetailFile[] {
  return report.files
    .filter((file) => file.rows.length > 0 || file.same_orders_as.length > 0 || file.used_in.length > 0)
    .map(detailFile);
}

// Whether a read has nothing to warn about: the Plan screen opens at once.
export const nothingToWarn = (report: ReportView, repeats: unknown[]): boolean =>
  report.summary.length === 0 && repeats.length === 0;
