// What became of a read's findings while it stands on New batch (new-batch.md › After the read): a
// file taken off or added changes no finding's number; a finding is solved when its file was taken
// off (repeated orders: fewer than two of its files are still listed) or when a Fix put all of it
// right. Each file keeps its number in the read; a file added since gets the next one. Pure, so it is
// tested without a window.

import { findingKey, type Finding } from "./findings";

// A finding as it stands now: solved; how much of it a Fix put right since the read; and its files
// taken off since, by their place in the read.
export interface FindingState {
  solved: boolean;
  fixed: number;
  gone: number[];
}

// Each finding's state by its mark. `listed`: whether a file of the read, by its place, is still
// listed; `latest`: the findings of the batch as the fixes since the read made it, `null` when none.
export function findingStates(
  findings: Finding[],
  listed: (input: number) => boolean,
  latest: Finding[] | null,
): Map<string, FindingState> {
  const now = new Map((latest ?? []).map((finding) => [findingKey(finding), finding.count]));
  const states = new Map<string, FindingState>();
  for (const finding of findings) {
    const gone = finding.files.filter((input) => !listed(input));
    const left = finding.files.length - gone.length;
    const fixed = finding.problem && latest ? Math.max(0, finding.count - (now.get(findingKey(finding)) ?? 0)) : 0;
    const takenOff = finding.files.length > 1 ? left < 2 : left === 0;
    states.set(finding.mark, { solved: takenOff || (fixed > 0 && fixed >= finding.count), fixed, gone });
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
    .map((finding) => ({ mark: finding.mark, problem: finding.problem, solved: solvedBy(finding, states) }));
  return marks.length === 0 ? { kind: "ok" } : { kind: "marks", marks };
}

// Why a finding is solved: a Fix put all of it right, or its file was taken off; `null` while it holds.
export function solvedBy(finding: Finding, states: Map<string, FindingState>): "fixed" | "taken_off" | null {
  const state = states.get(finding.mark);
  if (!state?.solved) return null;
  return state.fixed >= finding.count ? "fixed" : "taken_off";
}
