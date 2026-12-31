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
  done: "Marked as done",
  sent: "Sent",
  sentAt: (time: string) => `Sent ${time}, not marked as done`,
  notDone: "Not marked as done",
  // The page shown, found by its label: the box, and at its right end where the page is among those found.
  search: "Search",
  find: "Order or tracking ID",
  nth: (at: number, all: number) => `${at} of ${all}`,
  nextFound: "Next result (Enter)",
  notHere: "Not in this PDF",
  // The number of the page shown, a box to go to another by its number, and after it the PDF's pages: "9 / 35".
  page: "Page",
  goTo: "Go to page",
  ofPages: (n: number) => `/ ${n}`,
  // After the IDs of a label that fills more than one page.
  labelPages: (first: number, last: number) => `Pages ${range(first, last)}`,
  // In place of a page that could not be drawn; a press on it opens the viewer, which draws it its own way.
  notDrawn: (n: number) => `Page ${n} cannot be shown here. Click to open it in the viewer.`,
  // The arrows beside the page number, which the keys ← and → work too.
  before: "Previous page (←)",
  after: "Next page (→)",
  // Beside them, to either end of the PDF.
  first: "First page",
  last: "Last page",
  openPage: "Open the PDF at this page",
  // A chip's number: its page, or the first of its range.
  showPage: "Show this page",
  showFirst: "Show the first page",
  addPage: (n: number) => `Add page ${n}`,
  // The list, and under it how many pages **Print** prints.
  toReprint: "Pages to reprint",
  pages: "Pages",
  example: "-3, 7, 11-12, 30-",
  add: "Add",
  range,
  // A chip's ×, and its name for a screen reader.
  remove: "Remove from the list",
  removeLabel: (range: string) => `Remove ${range} from the list`,
  // Going through the list to check its pages one by one, and taking the page shown off it.
  previous: "Previous page in the list",
  next: "Next page in the list",
  removePage: "Remove this page from the list",
  notListed: "This page is not in the list",
  isListed: "This page is already in the list",
  left: pageCount,
  print: "Print",
  // Why the last button, the Day screen's **Printed** tick, is off.
  locked: "Read only is on. To turn it off, close Reprint and use the switch at the bottom of the page",
  // The dialog while the pages are made ready.
  preparing: "Preparing the pages",
  // Why nothing typed was added, though one part alone is named; each waits for what the press then did not do.
  notPages: (typed: string) => (outcome: string) => `${typed} is not a page or a range of pages. ${outcome}`,
  pastEnd: (page: number, pages: number) => (outcome: string) =>
    `There is no page ${page}: this PDF has ${pageCount(pages)}. ${outcome}`,
  backwards: (first: number, last: number) => (outcome: string) =>
    `${first}-${last} is in the wrong order. ${outcome} Type ${last}-${first}.`,
  typedTwice: (page: number) => (outcome: string) => `Page ${page} is typed twice. ${outcome}`,
  listed: (page: number) => (outcome: string) => `Page ${page} is already in the list. ${outcome}`,
  inRange: (page: number, first: number, last: number) => (outcome: string) =>
    `Page ${page} is already in the list, in ${range(first, last)}. ${outcome}`,
  // After **Add** or Enter, and after **Print**.
  notAdded: "Nothing was added.",
  notPrinted: "Nothing was printed.",
  askDiscard: (n: number, code: string): Question => ({
    title: "Discard the pages to reprint?",
    body: `${pageCount(n)} of ${code} ${n === 1 ? "is" : "are"} still in the list. The list will be lost.`,
    warning: true,
    ok: "Discard",
  }),
} as const;
