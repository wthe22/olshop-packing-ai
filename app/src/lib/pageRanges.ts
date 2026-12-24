// The pages the owner types to reprint, "7, 9, 11-12": each page or range apart, separated by commas or
// spaces. What cannot be meant is refused, so a slip of the finger never prints labels a second time: a
// page the PDF does not have, a range that runs backwards, a page that is in the list already.

import { texts } from "../texts";

// A page, or the pages from `first` to `last`, counted from 1.
export interface PageRange {
  first: number;
  last: number;
}

export const pagesOf = (ranges: PageRange[]): number[] =>
  ranges.flatMap(({ first, last }) => Array.from({ length: last - first + 1 }, (_, i) => first + i));

// The ranges typed, for a PDF of `pages` pages; or why, when one cannot be meant.
function typedRanges(typed: string, pages: number): PageRange[] | string {
  const words = texts.reprint;
  const ranges: PageRange[] = [];
  const parts = typed.replace(/\s*[-–]\s*/g, "-").split(/[\s,;]+/);
  for (const part of parts.filter((one) => one !== "")) {
    const found = /^(\d+)(?:-(\d+))?$/.exec(part);
    const first = Number(found?.[1] ?? 0);
    const last = Number(found?.[2] ?? first);
    if (first === 0 || last === 0) return words.notPages(part);
    if (Math.max(first, last) > pages) return words.pastEnd(Math.max(first, last), pages);
    if (last < first) return words.backwards(first, last);
    ranges.push({ first, last });
  }
  return ranges;
}

// `listed` with every range typed, in page order; or why, when one of them is wrong. A page the PDF does
// not have is said before one that is listed twice.
export function withTyped(typed: string, pages: number, listed: PageRange[]): PageRange[] | string {
  const added = typedRanges(typed, pages);
  if (typeof added === "string") return added;
  const ranges = [...listed];
  for (const { first, last } of added) {
    const twice = ranges.find((range) => range.first <= last && first <= range.last);
    if (twice) {
      const page = Math.max(first, twice.first);
      const inRange = listed.includes(twice) && twice.first !== twice.last;
      return inRange ? texts.reprint.inRange(page, twice.first, twice.last) : texts.reprint.listed(page);
    }
    ranges.push({ first, last });
  }
  return ranges.sort((a, b) => a.first - b.first);
}
