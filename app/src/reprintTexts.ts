// The Reprint screen's texts, part of `texts` (`texts.reprint`).

import type { Question } from "./lib/confirm.svelte";
import { count } from "./count";
import { formatShortDay } from "./dates";

const pageCount = (n: number) => count(n, "page", "pages");
// A chip: one page, or the first and last of a range.
const range = (first: number, last: number) => (first === last ? `${first}` : `${first}–${last}`);

export const reprintTexts = {
  // The Day screen's button, and why it is off.
  open: "Reprint",
  nonePrintable: "No group PDF of this date can be printed",
  title: (day: string) => `Reprint · ${formatShortDay(day)}`,
  // The list of the date's group PDFs, and what stands beside it until one is picked.
  pdfs: "Group PDFs",
  pick: "Choose the PDF that did not print properly.",
  // Over the numbers at the list's right: each PDF's pages.
  pagesHead: "Pages",
  // The last column of the list: each PDF's **Printed** tick on the Day screen, or that it was only *Sent*.
  printedHead: "Printed",
  printed: "Marked printed",
  sent: "Sent",
  sentAt: (time: string) => `Sent ${time}, not marked printed`,
  notPrinted: "Not marked printed",
  // The page shown, found by its label: the box, and at its right end where the page is among those found.
  search: "Search",
  find: "Order or tracking ID",
  nth: (at: number, all: number) => `${at} of ${all}`,
  nextFound: "Next one found (Enter)",
  notHere: "Not in this PDF",
  // The number of the page shown, a box to go to another by its number, and after it the PDF's pages: "9 / 35".
  page: "Page",
  goTo: "Type a page to go to it",
  ofPages: (n: number) => `/ ${n}`,
  // After the IDs of a label that fills more than one page.
  labelPages: (first: number, last: number) => `Pages ${range(first, last)}`,
  notDrawn: (n: number) => `Page ${n} cannot be shown.`,
  before: "Page before",
  after: "Page after",
  openPage: (n: number) => `Open page ${n} in the viewer`,
  showPage: (n: number) => `Show page ${n}`,
  addPage: (n: number) => `Add page ${n}`,
  // The list, and under it how many pages **Print** prints.
  toReprint: "Pages to reprint",
  pages: "Pages",
  example: "-3, 7, 11-12, 30-",
  add: "Add",
  range,
  remove: (range: string) => `Printed properly: take ${range} off the list`,
  // Going through the list to check its pages one by one, and taking the page shown off it.
  previous: "Previous page in the list",
  next: "Next page in the list",
  deletePage: (n: number) => `Delete page ${n}`,
  notListed: (n: number) => `Page ${n} is not in the list.`,
  left: pageCount,
  print: "Print",
  // In place of **Print** once the list is empty: the Day screen's **Printed** tick, and why it is off. Not *not
  // printed*: a PDF whose tick is taken off was most likely sent to the printer.
  mark: "Mark as done",
  unmark: "Mark as not done",
  locked: "Read only is on: close Reprint to reach its switch at the bottom of the page",
  // The dialog while the pages are made ready.
  preparing: "Preparing the pages",
  // Why nothing typed was added.
  notPages: (typed: string) => `${typed} is not a page or a range of pages.`,
  pastEnd: (page: number, pages: number) => `There is no page ${page}: this PDF has ${pageCount(pages)}.`,
  backwards: (first: number, last: number) => `${first}-${last} runs backwards: type ${last}-${first}.`,
  typedTwice: (page: number) => `Page ${page} is typed twice.`,
  listed: (page: number) => `Page ${page} is already in the list.`,
  inRange: (page: number, first: number, last: number) =>
    `Page ${page} is already in ${range(first, last)}: remove that first.`,
  askDiscard: (n: number, code: string): Question => ({
    title: "Discard the pages to reprint?",
    body: `${pageCount(n)} of ${code} ${n === 1 ? "has" : "have"} not been reprinted yet. The list will be lost.`,
    warning: true,
    ok: "Discard",
  }),
} as const;
