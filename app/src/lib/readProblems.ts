// A file's marks on the New batch file list, and what greys *Read labels*: a file that does not open,
// the same bytes as a file listed above it, and one a saved batch of the date read: each stops the
// read until it is taken off. Pure, so the marks and the words are tested without a window.

import type { FileCheck, ReadStop } from "./api/batch";
import { texts } from "../texts";

// One mark: its short words on the row, what to do (empty: nothing), and whether it stops a read.
export interface Mark {
  name: string;
  help: string;
  blocks: boolean;
}

const words = texts.readProblems;

// The marks a file carries before any read; `listed` is the list in reading order.
function fileMarks(file: FileCheck, at: number, listed: FileCheck[], number: (path: string) => number): Mark[] {
  const marks: Mark[] = [];
  if (file.problem !== null) {
    marks.push({ name: words.mark[file.problem], help: words.help[file.problem], blocks: true });
  }
  const first = listed.findIndex((other) => other.sha256 === file.sha256);
  if (first >= 0 && first < at) {
    marks.push({ name: words.mark.same_file(number(listed[first].path)), help: words.help.same_file, blocks: true });
  } else if (file.used_in_batch !== null) {
    marks.push({ name: words.mark.used_in(file.used_in_batch), help: words.help.used_in(file.used_in_batch), blocks: true });
  }
  return marks;
}

// Each listed file's marks by its path: its own, and a stopped read's about it that it does not carry
// already. `numbers`: each file's number by its path, as the list shows it; its place in the list when
// it has none.
export function marksByFile(
  listed: FileCheck[],
  stop: ReadStop | null,
  numbers: Map<string, number> = new Map(),
): Map<string, Mark[]> {
  const number = (path: string) => numbers.get(path) ?? listed.findIndex((file) => file.path === path) + 1;
  const marks = new Map<string, Mark[]>();
  const add = (path: string, mark: Mark) => {
    const known = marks.get(path) ?? [];
    if (!known.some((other) => other.name === mark.name)) marks.set(path, [...known, mark]);
  };
  listed.forEach((file, at) => fileMarks(file, at, listed, number).forEach((mark) => add(file.path, mark)));
  for (const problem of stop?.problems ?? []) {
    if (problem.path === null || problem.kind === "other") continue;
    if (problem.kind === "same_file") {
      if (!listed.some((file) => file.path === problem.other)) continue;
      add(problem.path, { name: words.mark.same_file(number(problem.other)), help: words.help.same_file, blocks: true });
    } else if (problem.kind === "used_in") {
      add(problem.path, { name: words.mark.used_in(problem.batch), help: words.help.used_in(problem.batch), blocks: true });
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

// A row's marker: the one mark's name, or how many.
export const marker = (marks: Mark[]): string =>
  marks.length === 1 ? marks[0].name : words.problems(marks.length);
