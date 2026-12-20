// What a read found, as New batch and the Sort screen show it (new-batch.md › After the read): one
// finding a kind for one set of files. A kind about one file gives a finding per file; repeated orders
// give one per set of files, the orders exactly those files share. Problems (each has a Fix) are
// numbered P1, P2 …, warnings W1, W2 …, each in the order of the first file they name. Pure, so the
// sets, the numbers and the counts are tested without a window.

import type { InputView, RepeatView } from "./api/batch";
import type { FileReport, ReportRow, ReportView, SummaryKind, What } from "./api/read";
import { texts } from "../texts";

// The problems, in the order their kinds stand: what a Fix can put right.
export const problemKinds = [
  "unknown_logo",
  "no_order_id",
  "courier_unknown",
  "no_tracking_id",
  "no_account",
  "differs",
] as const satisfies readonly SummaryKind[];

export type ProblemKind = (typeof problemKinds)[number];

// A finding's kind: a kind the read counts, or files holding the same orders as each other.
export type FindingKind = SummaryKind | "same_orders";

// Every kind, in the order a file's findings of one place stand.
const kindOrder: readonly FindingKind[] = [
  ...problemKinds,
  "not_read",
  "packing_list",
  "unknown_page",
  "no_area",
  "no_ship_by",
  "typed",
  "no_slip",
  "split",
  "total_differs",
  "repeats",
  "saved_earlier",
  "same_orders",
];

export const isProblem = (kind: FindingKind): kind is ProblemKind =>
  (problemKinds as readonly FindingKind[]).includes(kind);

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

// One line of a finding's table: the order (empty for pages left out), its file (by its place in the
// read, and its name) and pages, and what more is known (the clues, the totals), `null` when nothing.
export interface FindingLine {
  order: string;
  input: number;
  file: string;
  pages: string;
  detail: string | null;
}

// One finding of a read. `files`: the files it names, by their place in the read (from 0), in reading
// order; `left`: of repeated orders, the files whose copies are left out. `count`: pages for a run of
// pages, orders otherwise. `orders`: its Order IDs; `lines` the table of a kind about one file or of
// orders whose copies differ, `copies` the repeated orders the copies' table shows.
export interface Finding {
  mark: string;
  problem: boolean;
  kind: FindingKind;
  files: number[];
  left: number[];
  count: number;
  batches: number[];
  orders: string[];
  lines: FindingLine[];
  copies: RepeatView[];
}

type Found = Omit<Finding, "mark" | "problem">;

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

// The lines of a kind in the files given: the pages left out in reading order, the orders by Order ID.
function linesOf(files: { input: number; file: FileReport }[], kind: SummaryKind): FindingLine[] {
  const lines: FindingLine[] = [];
  for (const { input, file } of files) {
    for (const row of file.rows) {
      const found = row.what.filter((what) => kindOf(what) === kind);
      if (found.length === 0) continue;
      const details = found.map(detailOf).filter((detail) => detail !== null);
      lines.push({
        order: row.order_id ?? "",
        input,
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

// A kind's count and batches in one file's rows: a run of pages left out by its pages, an order once,
// an order saved earlier once.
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

// The kinds about orders held by several files, which the repeated orders give.
const shared = (kind: SummaryKind) => kind === "repeats" || kind === "differs";

// The findings of a kind about one file: a finding per kind per file.
function fileFindings(report: ReportView): Found[] {
  const found: Found[] = [];
  report.files.forEach((file, input) => {
    for (const kind of kindOrder) {
      if (kind === "same_orders" || shared(kind)) continue;
      const rows = file.rows.filter((row) => row.what.some((what) => kindOf(what) === kind));
      if (rows.length === 0) continue;
      const orders = [...new Set(rows.flatMap((row) => (row.order_id === null ? [] : [row.order_id])))];
      const counted = countOf(kind, rows);
      // The batch of an order saved earlier is said in the words when every order has the same.
      const said = kind === "saved_earlier" && counted.batches.length < 2;
      const lines = linesOf([{ input, file }], kind).map((line) => (said ? { ...line, detail: null } : line));
      found.push({ kind, files: [input], left: [], ...counted, orders, lines, copies: [] });
    }
  });
  return found;
}

const unique = (numbers: number[]) => [...new Set(numbers)].sort((a, b) => a - b);

// What a repeated order is: an order whose copies differ while it waits for its pick; copies left out
// as repeats; or nothing here (every copy left out for the batch that saved it: a finding of its file).
function repeatOf(order: RepeatView): { kind: SummaryKind; files: number[]; left: number[] } | null {
  const files = unique(order.copies.map((copy) => copy.file - 1));
  if (order.difference !== null && !order.picked) return { kind: "differs", files, left: [] };
  if (order.kept === null && order.saved !== null) return null;
  const left = unique(order.copies.filter((copy) => copy.copy !== order.kept).map((copy) => copy.file - 1));
  return left.length === 0 ? null : { kind: "repeats", files, left };
}

// The orders of files that hold the same orders as each other, every copy printing the same: each
// file holds only orders every one of them holds. `null` when the files are not such.
function sameOrders(files: number[], repeats: RepeatView[], inputs: InputView[]): RepeatView[] | null {
  if (files.length < 2) return null;
  const all = repeats.filter((order) => files.every((file) => order.copies.some((copy) => copy.file - 1 === file)));
  if (all.some((order) => order.difference !== null)) return null;
  return files.every((file) => inputs[file]?.orders === all.length) ? all : null;
}

// The findings of the repeated orders: one per kind and set of files (and files left out).
function repeatFindings(report: ReportView, repeats: RepeatView[], inputs: InputView[]): Found[] {
  const groups = new Map<string, Found>();
  for (const order of repeats) {
    const is = repeatOf(order);
    if (is === null) continue;
    const key = `${is.kind}|${is.files.join(",")}|${is.left.join(",")}`;
    const group = groups.get(key) ?? { ...is, count: 0, batches: [], orders: [], lines: [], copies: [] };
    group.count += 1;
    group.orders.push(order.order_id);
    group.copies.push(order);
    groups.set(key, group);
  }
  return [...groups.values()].map((group) => {
    if (group.kind === "differs") {
      const files = group.files.map((input) => ({ input, file: report.files[input] })).filter((at) => at.file);
      const lines = linesOf(files, "differs").filter((line) => group.orders.includes(line.order));
      return { ...group, lines };
    }
    const same = sameOrders(group.files, repeats, inputs);
    if (same === null) return group;
    const orders = same.map((order) => order.order_id);
    return { ...group, kind: "same_orders", count: same.length, orders, copies: same };
  });
}

// Numbered in the order of the first file each names, then by kind, then by the files.
function numbered(found: Found[], problem: boolean): Finding[] {
  const at = (finding: Found) => kindOrder.indexOf(finding.kind);
  return found
    .filter((finding) => isProblem(finding.kind) === problem)
    .sort(
      (a, b) =>
        a.files[0] - b.files[0] ||
        at(a) - at(b) ||
        a.files.join(",").localeCompare(b.files.join(",")) ||
        a.left.join(",").localeCompare(b.left.join(",")),
    )
    .map((finding, i) => ({ ...finding, mark: `${problem ? "P" : "W"}${i + 1}`, problem }));
}

// The findings of a read: the problems P1 …, then the warnings W1 ….
export function findingsOf(read: { report: ReportView; repeats: RepeatView[]; inputs: InputView[] }): Finding[] {
  const found = [...fileFindings(read.report), ...repeatFindings(read.report, read.repeats, read.inputs)];
  return [...numbered(found, true), ...numbered(found, false)];
}

// What a finding is, the same in two reads of the same files: its kind and files.
export const findingKey = (finding: Finding): string =>
  `${finding.kind}|${finding.files.join(",")}|${finding.left.join(",")}`;

// The files a problem names, by their place in the read: a read again reads them first.
export const problemInputs = (findings: Finding[]): number[] =>
  unique(findings.filter((finding) => finding.problem).flatMap((finding) => finding.files));
