// What a read found, as New batch and the Sort screen show it: the problems (each has a Fix) and the
// warnings, a row per kind with its count and the table it opens; each file's own counts; and what a
// fix has put right since the read. Pure, so the counts and the words are tested without a window.

import type { FileReport, ReportRow, ReportView, SummaryKind, SummaryLine, What } from "./api/read";
import { texts } from "../texts";

// The problems, in the order their rows stand: what a Fix can put right.
export const problemKinds = [
  "unknown_logo",
  "no_order_id",
  "courier_unknown",
  "no_tracking_id",
  "no_account",
  "differs",
] as const satisfies readonly SummaryKind[];

export type ProblemKind = (typeof problemKinds)[number];

export const isProblem = (kind: SummaryKind): kind is ProblemKind =>
  (problemKinds as readonly SummaryKind[]).includes(kind);

// Whether the read has a problem left.
export const hasProblems = (report: ReportView): boolean => report.summary.some((line) => isProblem(line.kind));

// The row a thing wrong is counted in, as the back end counts it.
export function kindOf(what: What): SummaryKind {
  switch (what.kind) {
    case "not_read":
      if (what.reason === "packing_list") return "packing_list";
      return what.reason === "no_order_id" ? "no_order_id" : "not_read";
    case "courier_doubt":
      return "courier_unknown";
    case "repeat":
      return "repeats";
    case "saved_in":
      return "saved_earlier";
    default:
      return what.kind;
  }
}

// One line of a row's table: the order (empty for pages left out), its file and pages, and what more
// is known (the clues, the totals), `null` when nothing.
export interface FindingLine {
  order: string;
  file: string;
  pages: string;
  detail: string | null;
}

// A row of a card: its kind, count and words, and its table's lines.
export interface FindingRow {
  kind: SummaryKind;
  count: number;
  words: string;
  lines: FindingLine[];
}

const words = texts.findings;

function detailOf(what: What): string | null {
  switch (what.kind) {
    case "not_read":
      return what.reason === "not_a_label" || what.reason === "other_order" ? words.why[what.reason] : null;
    case "courier_doubt":
      return words.clues(what.logos, what.forms);
    case "courier_unknown":
      return words.clues([], []);
    case "typed":
      return words.given[what.field];
    case "total_differs":
      return words.totals(what.printed, what.sum);
    case "saved_in":
      return words.batch(what.batch);
    case "unknown_page":
      return words.unknownPage(what.page);
    default:
      return null;
  }
}

// The lines of a kind, from the files given: the pages left out in reading order, the orders by Order ID.
function linesOf(files: FileReport[], kind: SummaryKind): FindingLine[] {
  if (kind === "same_orders") {
    return files
      .filter((file) => file.same_orders_as.length > 0)
      .map((file) => ({ order: "", file: file.name, pages: "", detail: file.same_orders_as.join(", ") }));
  }
  const lines: FindingLine[] = [];
  for (const file of files) {
    for (const row of file.rows) {
      const found = row.what.filter((what) => kindOf(what) === kind);
      if (found.length === 0) continue;
      const details = found.map(detailOf).filter((detail) => detail !== null);
      lines.push({
        order: row.order_id ?? "",
        file: file.name,
        pages: words.pages(row.pages),
        detail: details.length === 0 ? null : details.join(" · "),
      });
    }
  }
  return lines
    .map((line, at) => ({ line, at }))
    .sort((a, b) => a.line.order.localeCompare(b.line.order, undefined, { numeric: true }) || a.at - b.at)
    .map(({ line }) => line);
}

// The batch of an order saved earlier is said on the row when every order has the same.
function rowOf(files: FileReport[], line: SummaryLine): FindingRow {
  const lines = linesOf(files, line.kind);
  const same = line.kind === "saved_earlier" && line.batches.length < 2;
  return {
    kind: line.kind,
    count: line.count,
    words: words.row[line.kind](line.count, line.batches),
    lines: same ? lines.map((found) => ({ ...found, detail: null })) : lines,
  };
}

// The rows of the two cards, each in the summary's order.
export function findingRows(report: ReportView): { problems: FindingRow[]; warnings: FindingRow[] } {
  const rows = report.summary.map((line) => rowOf(report.files, line));
  return {
    problems: rows.filter((row) => isProblem(row.kind)),
    warnings: rows.filter((row) => !isProblem(row.kind)),
  };
}

// Each file's warnings by its path, on New batch under the file: a row per kind in the summary's
// order, its table only the file's lines, counted as the back end counts the batch's: a run of pages
// left out by its pages, an order once a kind, an order saved earlier once. Holding the same orders
// as other files is a row with no count and no table, naming them by their numbers in reading order.
export function fileWarnings(report: ReportView): Map<string, FindingRow[]> {
  const kinds = report.summary.map((line) => line.kind).filter((kind) => !isProblem(kind));
  const numberOf = (name: string) => report.files.findIndex((file) => file.name === name) + 1;
  const warnings = new Map<string, FindingRow[]>();
  for (const file of report.files) {
    const rows: FindingRow[] = [];
    for (const kind of kinds) {
      if (kind === "same_orders") {
        if (file.same_orders_as.length === 0) continue;
        const numbers = file.same_orders_as.map(numberOf).filter((n) => n > 0);
        rows.push({ kind, count: 0, words: words.sameAs(numbers), lines: [] });
        continue;
      }
      const found = file.rows.filter((row) => row.what.some((what) => kindOf(what) === kind));
      if (found.length === 0) continue;
      rows.push(rowOf([file], { kind, ...countOf(kind, found) }));
    }
    if (rows.length > 0) warnings.set(file.path, rows);
  }
  return warnings;
}

// A kind's count and batches in one file's rows.
function countOf(kind: SummaryKind, rows: ReportRow[]): { count: number; batches: number[] } {
  if (kind === "saved_earlier") {
    const batches = new Set<number>();
    for (const row of rows) for (const what of row.what) if (what.kind === "saved_in") batches.add(what.batch);
    const orders = new Set(rows.map((row) => row.order_id));
    return { count: orders.size, batches: [...batches].sort((a, b) => a - b) };
  }
  const count = rows.reduce((sum, row) => sum + (row.order_id === null ? row.pages[1] - row.pages[0] + 1 : 1), 0);
  return { count, batches: [] };
}

// What a file holds, each place once: a page of a run left out, an order otherwise, a problem when
// anything on it is one, else a warning; a file holding the same orders as another is one warning more.
// So no count passes the file's pages.
export interface FileCount {
  problems: number;
  warnings: number;
}

export function fileCounts(report: ReportView): Map<string, FileCount> {
  const counts = new Map<string, FileCount>();
  for (const file of report.files) {
    const problems = new Set<string>();
    const warnings = new Set<string>();
    for (const row of file.rows) {
      if (row.what.length === 0) continue;
      const into = row.what.some((what) => isProblem(kindOf(what))) ? problems : warnings;
      for (const place of placesOf(row)) into.add(place);
    }
    for (const place of problems) warnings.delete(place);
    const same = file.same_orders_as.length > 0 ? 1 : 0;
    counts.set(file.path, { problems: problems.size, warnings: warnings.size + same });
  }
  return counts;
}

// An order by its Order ID, a run left out by its pages.
function placesOf(row: ReportRow): string[] {
  if (row.order_id !== null) return [row.order_id];
  const pages: string[] = [];
  for (let page = row.pages[0]; page <= row.pages[1]; page++) pages.push(`p${page}`);
  return pages;
}

// How many of a row a fix has put right since the read shown: its count then less its count now.
export function fixedCount(kind: SummaryKind, shown: ReportView, latest: ReportView): number {
  const countIn = (report: ReportView) => report.summary.find((line) => line.kind === kind)?.count ?? 0;
  return Math.max(0, countIn(shown) - countIn(latest));
}

// The listed files with a problem, by path: a read again reads them first.
export function problemFiles(report: ReportView): string[] {
  return [...fileCounts(report).entries()].filter(([, count]) => count.problems > 0).map(([path]) => path);
}
