// The pages the owner types to reprint, "-3, 7, 11-12, 30-": each page or range apart, separated by commas or
// spaces; a range with no first page starts at 1, one with no last page runs to the end. What cannot be meant
// is refused, so a slip of the finger never prints labels a second time: a page the PDF does not have, a range
// that runs backwards, a page that is in the list already.
//
// "11 - 12" is a range too. "30- 7", a space at one side of the dash only, is one when it can be: it would run
// backwards, so it is 30 to the end, and 7.

import { texts } from "../texts";

// Why what was typed is refused, waiting for what the press then did not do: *Nothing was added.*
export type Refusal = (outcome: string) => string;

// A page, or the pages from `first` to `last`, counted from 1.
export interface PageRange {
  first: number;
  last: number;
}

export const pagesOf = (ranges: PageRange[]): number[] =>
  ranges.flatMap(({ first, last }) => Array.from({ length: last - first + 1 }, (_, i) => first + i));

// `ranges` without `page`: of a range, what stands before it and what stands after it stay.
export const withoutPage = (ranges: PageRange[], page: number): PageRange[] =>
  ranges.flatMap((range) => {
    if (page < range.first || range.last < page) return [range];
    const rest = [
      { first: range.first, last: page - 1 },
      { first: page + 1, last: range.last },
    ];
    return rest.filter(({ first, last }) => first <= last);
  });

// The ranges typed, for a PDF of `pages` pages; or why, when one cannot be meant.
function typedRanges(typed: string, pages: number): PageRange[] | Refusal {
  const words = texts.reprint;
  const ranges: PageRange[] = [];
  const joined = typed.replace(/–/g, "-").replace(/(\d+)(\s*)-(\s*)(\d+)/g, (both, from, before, after, to) => {
    const apart = (before === "") !== (after === "") && Number(to) < Number(from);
    return apart ? both : `${from}-${to}`;
  });
  const parts = joined.split(/[\s,;]+/);
  for (const part of parts.filter((one) => one !== "")) {
    if (!/^(\d+|\d+-\d*|-\d+)$/.test(part)) return words.notPages(part);
    const [from, to] = part.split("-");
    const first = from === "" ? 1 : Number(from);
    const last = to === undefined ? first : to === "" ? pages : Number(to);
    if (first === 0 || last === 0) return words.notPages(part);
    if (Math.max(first, last) > pages) return words.pastEnd(Math.max(first, last), pages);
    if (last < first) return words.backwards(first, last);
    ranges.push({ first, last });
  }
  return ranges;
}

// `listed` with every range typed, in page order; or why, when one of them is wrong. A page the PDF does
// not have is said before one that is listed twice.
export function withTyped(typed: string, pages: number, listed: PageRange[]): PageRange[] | Refusal {
  const added = typedRanges(typed, pages);
  if (typeof added === "function") return added;
  const ranges = [...listed];
  for (const { first, last } of added) {
    const twice = ranges.find((range) => range.first <= last && first <= range.last);
    if (twice) {
      const page = Math.max(first, twice.first);
      if (!listed.includes(twice)) return texts.reprint.typedTwice(page);
      return twice.first === twice.last
        ? texts.reprint.listed(page)
        : texts.reprint.inRange(page, twice.first, twice.last);
    }
    ranges.push({ first, last });
  }
  return ranges.sort((a, b) => a.first - b.first);
}
