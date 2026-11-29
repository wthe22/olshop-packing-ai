// A stopped read's problems as the file list shows them: each under its file's row, a file that
// does not open marked even before a read, and the problems about no one file under the list.
// Pure, so the grouping and the words are tested without a window.

import type { FileCheck, ReadProblem, ReadStop } from "./api/batch";
import { texts } from "../texts";

// One problem in the screen's words: a short name, the pages, and what to do.
export interface ProblemLine {
  name: string;
  pages: string;
  help: string;
}

// `1–3, 7`: the pages, a run of three or more written as its ends.
export function pageList(pages: number[]): string {
  const parts: string[] = [];
  let at = 0;
  while (at < pages.length) {
    let end = at;
    while (end + 1 < pages.length && pages[end + 1] === pages[end] + 1) end += 1;
    if (end - at >= 2) parts.push(`${pages[at]}–${pages[end]}`);
    else parts.push(...pages.slice(at, end + 1).map(String));
    at = end + 1;
  }
  return parts.join(", ");
}

export function problemLine(problem: ReadProblem): ProblemLine {
  const pages = problem.pages.length === 0 ? "" : texts.readProblems.problemPages(problem.pages, pageList(problem.pages));
  switch (problem.kind) {
    case "other":
      return { name: problem.message, pages, help: "" };
    case "continues_another":
      return {
        name: texts.readProblems.problemName.continues_another,
        pages,
        help: texts.readProblems.mixedUp(problem.order_id, problem.copy_of),
      };
    default:
      return { name: texts.readProblems.problemName[problem.kind], pages, help: texts.readProblems.problemHelp[problem.kind] };
  }
}

// Each listed file's problems by its name: the stop's, else *Not a readable PDF* for a file listed
// without pages; and the stop's problems about no file listed.
export function problemsByFile(
  listed: FileCheck[],
  stop: ReadStop | null,
): { byFile: Map<string, ProblemLine[]>; unfiled: ProblemLine[] } {
  const byFile = new Map<string, ProblemLine[]>();
  const unfiled: ProblemLine[] = [];
  const names = new Set(listed.map((file) => file.name));
  for (const problem of stop?.problems ?? []) {
    if (problem.file !== null && names.has(problem.file)) {
      byFile.set(problem.file, [...(byFile.get(problem.file) ?? []), problemLine(problem)]);
    } else {
      unfiled.push(problemLine(problem));
    }
  }
  for (const file of listed) {
    if (file.pages === null && !byFile.has(file.name)) {
      byFile.set(file.name, [problemLine({ file: file.name, pages: [], kind: "not_pdf" })]);
    }
  }
  return { byFile, unfiled };
}

// A row's marker: the one problem's name, or how many.
export const marker = (lines: ProblemLine[]): string =>
  lines.length === 1 ? lines[0].name : texts.readProblems.problems(lines.length);
