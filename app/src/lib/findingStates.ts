// What became of a read's findings while it stands on New batch (new-batch.md › After the read): a
// file taken off or added changes no finding's number. A file added is not in the batch and changes
// nothing. After ×, a line says what is left of it in the batch as it now is, matched by what it is
// about: the rows of a kind about one file in its files still listed; repeated orders and orders whose
// copies differ by their Order IDs, the copy kept as the batch now keeps it. Nothing left: solved. A
// Fix keeps the count and says how much it put right; all of it: solved. Each file keeps its number in
// the read; a file added since gets the next one. Pure, so it is tested without a window.

import type { ReadResult, RepeatView } from "./api/batch";
import type { SummaryKind } from "./api/read";
import { findingKey, findingsOf, heldIn, type Finding } from "./findings";

// A read, or the batch as the fixes and the files taken off since the read made it.
export type Read = Pick<ReadResult, "inputs" | "report" | "repeats">;

// A finding as its line says it now. `solved`: why nothing of it holds, a Fix put all of it right
// or its files were taken off, `null` while it holds. `count`, `batches`, `left` (the files whose
// copies are left out) and `copies` (the copy kept as now): what is left of it, as read once nothing
// is. `fixed`: how much of it a Fix put right; `gone`: its files taken off. Files by their place in
// the read.
export interface FindingState {
  solved: "fixed" | "taken_off" | null;
  count: number;
  batches: number[];
  left: number[];
  copies: RepeatView[];
  fixed: number;
  gone: number[];
}

// What is left of a finding about repeated orders in its files still listed (`kept`), from the
// batch's orders (`views`; `placeOf` its copy's file by place in the read): an order that still has a
// copy left out there, or still differs (from a batch saved today, one copy is enough), a picked one
// put right.
function ofCopies(finding: Finding, kept: number[], views: Map<string, RepeatView>, placeOf: (file: number) => number) {
  let count = 0;
  let fixed = 0;
  const left = new Set<number>();
  const copies = finding.copies.map((order) => {
    const now = views.get(order.order_id);
    const there = (now?.copies ?? []).filter((copy) => kept.includes(placeOf(copy.file)));
    if (now && finding.kind === "differs") {
      const differs = now.difference !== null && there.length >= (now.saved ? 1 : 2);
      count += Number(differs);
      fixed += Number(differs && now.picked);
    } else if (now && there.length >= 2) {
      count += 1;
      for (const copy of there) if (copy.copy !== now.kept) left.add(placeOf(copy.file));
    }
    // The read's copy at the place and page of the copy kept now.
    const keptNow = now?.copies.find((copy) => copy.copy === now.kept);
    const same = order.copies.find(
      (copy) => keptNow && copy.file - 1 === placeOf(keptNow.file) && copy.page_start === keptNow.page_start,
    );
    return same ? { ...order, kept: same.copy } : order;
  });
  return { count, fixed, left: [...left].sort((a, b) => a - b), copies };
}

// Each finding's state by its mark. `read`: the read shown; `listed`: the paths listed now;
// `latest`: the batch as it now is, `null` while nothing was done since the read.
export function findingStates(
  findings: Finding[],
  read: Read,
  listed: string[],
  latest: Read | null,
): Map<string, FindingState> {
  const paths = read.inputs.map((input) => input.path);
  const batch = latest ?? read;
  const placeOf = (file: number) => paths.indexOf(batch.inputs[file - 1]?.path ?? "");
  const views = new Map(batch.repeats.map((order) => [order.order_id, order]));
  const latestPaths = batch.inputs.map((input) => input.path);
  const still = new Map(latest ? findingsOf(latest).map((finding) => [findingKey(finding, latestPaths), finding.count]) : []);
  const isListed = (input: number) => listed.includes(paths[input]);
  const states = new Map<string, FindingState>();
  for (const finding of findings) {
    const gone = finding.files.filter((input) => !isListed(input));
    const kept = finding.files.filter(isListed);
    let now: { count: number; fixed: number; batches: number[]; left: number[]; copies: RepeatView[] };
    if (finding.kind === "repeats" || finding.kind === "same_orders" || finding.kind === "differs") {
      now = { ...ofCopies(finding, kept, views, placeOf), batches: [] };
    } else {
      const held = heldIn(read.report, finding.kind as SummaryKind, kept);
      const put = finding.problem && latest && held.count > 0 ? held.count - (still.get(findingKey(finding, paths, isListed)) ?? 0) : 0;
      now = { ...held, fixed: Math.max(0, put), left: [], copies: finding.copies };
    }
    const solved = now.count === 0 ? "taken_off" : now.fixed >= now.count ? "fixed" : null;
    const shown = now.count === 0 ? finding : now;
    const { count, batches, left, copies } = shown;
    states.set(finding.mark, { solved, count, batches, left, copies, fixed: now.fixed, gone });
  }
  return states;
}

// The numbers of the files added since the read, by path: `added` with the next numbers for `paths`,
// after the read's own and every number given since.
export function numberAdded(readCount: number, added: Map<string, number>, paths: string[]): Map<string, number> {
  const next = new Map(added);
  let number = Math.max(readCount, ...added.values());
  for (const path of paths) if (!next.has(path)) next.set(path, (number += 1));
  return next;
}

// Each listed file's number by path: its place in the read, or the number it was given when added;
// before any read, its place in the list.
export function fileNumbers(read: string[] | null, listed: string[], added: Map<string, number>): Map<string, number> {
  if (read === null) return new Map(listed.map((path, at) => [path, at + 1]));
  const given = numberAdded(read.length, added, listed.filter((path) => !read.includes(path)));
  return new Map(listed.map((path) => [path, read.includes(path) ? read.indexOf(path) + 1 : (given.get(path) ?? 0)]));
}

// What the list says beside a file after a read: still being read again, added since the read, nothing
// found in it, or the marks of the findings that name it, problems first, each in its number's order.
export type FileFound =
  | { kind: "reading" | "not_read" | "ok" }
  | { kind: "marks"; marks: { mark: string; problem: boolean; solved: "fixed" | "taken_off" | null }[] };

// `input`: the file's place in the read shown, `null` when it is not in it.
export function fileFound(input: number | null, findings: Finding[], states: Map<string, FindingState>): FileFound {
  if (input === null) return { kind: "not_read" };
  const marks = findings
    .filter((finding) => finding.files.includes(input))
    .map((finding) => ({ mark: finding.mark, problem: finding.problem, solved: states.get(finding.mark)?.solved ?? null }));
  return marks.length === 0 ? { kind: "ok" } : { kind: "marks", marks };
}
