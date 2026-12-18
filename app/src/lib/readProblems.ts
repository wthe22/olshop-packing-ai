// A file's marks on the New batch file list, and what greys *Read labels*: a file that does not open,
// the same bytes as a file listed above it, and one a saved batch of the date read: each stops the
// read until it is taken off. After a read, each file's status beside its name and the order the list
// is shown in. Pure, so the marks and the words are tested without a window.

import type { FileCheck, ReadStop } from "./api/batch";
import type { ReportView } from "./api/read";
import { fileCounts } from "./findings";
import { texts } from "../texts";

// One mark: its short words on the row, what to do (empty: nothing), and whether it stops a read.
export interface Mark {
  name: string;
  help: string;
  blocks: boolean;
}

const words = texts.readProblems;

// The marks a file carries before any read; `listed` is the list in reading order.
function fileMarks(file: FileCheck, at: number, listed: FileCheck[]): Mark[] {
  const marks: Mark[] = [];
  if (file.problem !== null) {
    marks.push({ name: words.mark[file.problem], help: words.help[file.problem], blocks: true });
  }
  const first = listed.findIndex((other) => other.sha256 === file.sha256);
  if (first >= 0 && first < at) {
    marks.push({ name: words.mark.same_file(first + 1), help: words.help.same_file, blocks: true });
  } else if (file.used_in_batch !== null) {
    marks.push({ name: words.mark.used_in(file.used_in_batch), help: words.help.used_in, blocks: true });
  }
  return marks;
}

// Each listed file's marks by its path: its own, and a stopped read's about it that it does not carry
// already.
export function marksByFile(listed: FileCheck[], stop: ReadStop | null): Map<string, Mark[]> {
  const marks = new Map<string, Mark[]>();
  const add = (path: string, mark: Mark) => {
    const known = marks.get(path) ?? [];
    if (!known.some((other) => other.name === mark.name)) marks.set(path, [...known, mark]);
  };
  listed.forEach((file, at) => fileMarks(file, at, listed).forEach((mark) => add(file.path, mark)));
  for (const problem of stop?.problems ?? []) {
    if (problem.path === null || problem.kind === "other") continue;
    if (problem.kind === "same_file") {
      const other = listed.findIndex((file) => file.path === problem.other);
      if (other >= 0) add(problem.path, { name: words.mark.same_file(other + 1), help: words.help.same_file, blocks: true });
    } else if (problem.kind === "used_in") {
      add(problem.path, { name: words.mark.used_in(problem.batch), help: words.help.used_in, blocks: true });
    } else {
      add(problem.path, { name: words.mark[problem.kind], help: words.help[problem.kind], blocks: true });
    }
  }
  return marks;
}

// How many listed files a read cannot take as they are.
export function blockedFiles(marks: Map<string, Mark[]>): number {
  return [...marks.values()].filter((list) => list.some((mark) => mark.blocks)).length;
}

// What a stopped read says about no one listed file.
export function unfiledLines(stop: ReadStop | null, listed: FileCheck[]): string[] {
  const paths = new Set(listed.map((file) => file.path));
  return (stop?.problems ?? []).flatMap((problem) =>
    problem.kind === "other" && (problem.path === null || !paths.has(problem.path)) ? [problem.message] : [],
  );
}

// The stop once files are taken off or added: a problem stays while its file is listed, a *Same
// file* while the other file is listed too; one about no file goes, as the next read says it again
// if it still holds. `null` once none is left and no rules file is wrong.
export function stillListed(stop: ReadStop | null, listed: FileCheck[]): ReadStop | null {
  if (stop === null) return null;
  const paths = new Set(listed.map((file) => file.path));
  const problems = stop.problems.filter(
    (problem) =>
      problem.path !== null &&
      paths.has(problem.path) &&
      (problem.kind !== "same_file" || paths.has(problem.other)),
  );
  return problems.length === 0 && stop.rules === null ? null : { problems, rules: stop.rules };
}

// What a read found in a file, beside its name: nothing, its problems (a file with both says its
// problems), its warnings; or that it is still being read while the files with problems already were.
export type FileStatus = { kind: "ok" } | { kind: "problems" | "warnings"; n: number } | { kind: "reading" };

// Each file's status by its path, from the read shown; `reading`: the paths still being read.
export function fileStatuses(report: ReportView | null, reading: string[]): Map<string, FileStatus> {
  const statuses = new Map<string, FileStatus>();
  for (const [path, count] of report === null ? [] : fileCounts(report)) {
    if (count.problems > 0) statuses.set(path, { kind: "problems", n: count.problems });
    else if (count.warnings > 0) statuses.set(path, { kind: "warnings", n: count.warnings });
    else statuses.set(path, { kind: "ok" });
  }
  for (const path of reading) if (statuses.has(path)) statuses.set(path, { kind: "reading" });
  return statuses;
}

const RANK: Record<FileStatus["kind"], number> = { ok: 0, reading: 0, warnings: 1, problems: 2 };

// The list as shown, each file with its number in reading order: after a read, the files it found
// nothing in first, then those with warnings, then those with problems, next to the Problems card;
// the reading order is kept within each part. A file being read keeps its place.
export function shownOrder(
  listed: FileCheck[],
  statuses: Map<string, FileStatus>,
  report: ReportView | null,
): { file: FileCheck; number: number }[] {
  const numbered = listed.map((file, at) => ({ file, number: at + 1 }));
  if (report === null) return numbered;
  const placed = fileStatuses(report, []);
  const rank = (path: string) => RANK[placed.get(path)?.kind ?? "ok"];
  return numbered
    .map((item, at) => ({ item, at }))
    .sort((a, b) => rank(a.item.file.path) - rank(b.item.file.path) || a.at - b.at)
    .map(({ item }) => item);
}

// A row's marker: the one mark's name, or how many.
export const marker = (marks: Mark[]): string =>
  marks.length === 1 ? marks[0].name : words.problems(marks.length);
