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

// `listed` numbers the other files a problem names, as the list now stands.
export function problemLine(problem: ReadProblem, listed: FileCheck[]): ProblemLine {
  const pages = problem.pages.length === 0 ? "" : texts.readProblems.problemPages(problem.pages, pageList(problem.pages));
  switch (problem.kind) {
    case "same_orders": {
      const numbers = problem.others.map((path) => listed.findIndex((file) => file.path === path) + 1).filter((n) => n > 0);
      return {
        name: texts.readProblems.sameOrders(problem.orders, numbers.sort((a, b) => a - b)),
        pages,
        help: texts.readProblems.sameOrdersHelp,
      };
    }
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

// Each listed file's problems by its path: the stop's, else *Not a readable PDF* for a file listed
// without pages; and the stop's problems about no file listed.
export function problemsByFile(
  listed: FileCheck[],
  stop: ReadStop | null,
): { byFile: Map<string, ProblemLine[]>; unfiled: ProblemLine[] } {
  const byFile = new Map<string, ProblemLine[]>();
  const unfiled: ProblemLine[] = [];
  const paths = new Set(listed.map((file) => file.path));
  for (const problem of stop?.problems ?? []) {
    if (problem.path !== null && paths.has(problem.path)) {
      byFile.set(problem.path, [...(byFile.get(problem.path) ?? []), problemLine(problem, listed)]);
    } else {
      unfiled.push(problemLine(problem, listed));
    }
  }
  for (const file of listed) {
    if (file.pages === null && !byFile.has(file.path)) {
      byFile.set(file.path, [problemLine({ path: file.path, pages: [], kind: "not_pdf" }, listed)]);
    }
  }
  return { byFile, unfiled };
}

// The stop once files are taken off or added: each file's problems stay while it is listed, as the
// read found them (a file's pages are read on their own, so another file changes none of them); a
// file's *Same orders as file n* stays while one of those files is listed too. A problem about no
// one file goes, as it was about the whole selection read (*All 3 orders were already saved*) and
// the next read says it again if it still holds. `null` once none is left.
export function stillListed(stop: ReadStop | null, listed: FileCheck[]): ReadStop | null {
  const paths = new Set(listed.map((file) => file.path));
  const problems = (stop?.problems ?? []).flatMap((problem): ReadProblem[] => {
    if (problem.path === null || !paths.has(problem.path)) return [];
    if (problem.kind !== "same_orders") return [problem];
    const others = problem.others.filter((path) => paths.has(path));
    return others.length === 0 ? [] : [{ ...problem, others }];
  });
  return problems.length === 0 ? null : { problems };
}

// A row's marker: the one problem's name, or how many.
export const marker = (lines: ProblemLine[]): string =>
  lines.length === 1 ? lines[0].name : texts.readProblems.problems(lines.length);
