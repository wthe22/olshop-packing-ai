// The texts of what a read found, on New batch under the file list and on the Sort screen
// (new-batch.md › After the read): each file's status, the Problems and Warnings cards, a row's table
// and a Fix's step; part of `texts` (`texts.findings`).

import { count, listed } from "./count";
import type { PageReason, SummaryKind } from "./lib/api/read";

// A finding's words: its kind, its count and the saved batches; of repeated orders, the files whose
// copies are left out, by their numbers.
interface FindingWords {
  kind: SummaryKind | "same_orders";
  count: number;
  batches: number[];
  left: number[];
}

// Why a finding is solved, on its mark's hover.
const SOLVED = { fixed: ": fixed, read again", taken_off: ": its file was taken off" };

const orders = (n: number) => (n === 1 ? "order" : "orders");
const pages = (n: number) => (n === 1 ? "page" : "pages");

// "J&T Express", "J&T Express or SiCepat".
const either = (names: string[]) =>
  names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} or ${names[names.length - 1]}`;

// "Anteraja and IDX".
const both = (names: string[]) =>
  names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;

export const findingsTexts = {
  // Beside a file's name: nothing found in it, not yet read, or added since the read.
  ok: "OK",
  reading: "Reading",
  notRead: "Not read",
  // Under the list while files added since the read are listed, and on the buttons that wait.
  unread: (n: number) => `${count(n, "file", "files")} not read. Read labels to go on.`,
  unreadTitle: (n: number) => `${count(n, "file", "files")} not read. Read labels first.`,
  // A finding's mark on hover: "Problem P1", "Warning W2: its file was taken off".
  markTitle: (mark: string, problem: boolean, solved: "fixed" | "taken_off" | null) =>
    `${problem ? "Problem" : "Warning"} ${mark}${solved === null ? "" : SOLVED[solved]}`,
  // A file a finding names, taken off since the read, on hover.
  takenOff: (name: string) => `${name} (taken off)`,
  // A finding's words: "2 pages with no Order ID", "1 order repeated: the copy in file 2 left out".
  finding: ({ kind, count: n, batches, left }: FindingWords) => {
    if (kind !== "repeats" && kind !== "same_orders") return `${n} ${findingsTexts.row[kind](n, batches)}`;
    const copies = n * left.length;
    const files = `${left.length === 1 ? "file" : "files"} ${listed(left)}`;
    const what = copies === 1 ? "copy" : "copies";
    const repeated = `${count(n, "order", "orders")} repeated: the ${what} in ${files} left out`;
    return kind === "same_orders" ? `All ${repeated}` : repeated;
  },
  // The cards' heads; on the Sort screen the problems left are ignored.
  problemsHead: "Problems",
  ignoredHead: "Problems ignored",
  warningsHead: "Warnings",
  // A kind's words after its count: "pages with no Order ID".
  row: {
    unknown_logo: (n: number) => `${orders(n)} with an unknown logo`,
    no_order_id: (n: number) => `${pages(n)} with no Order ID`,
    courier_unknown: (n: number) => `${orders(n)} with an unknown courier`,
    no_tracking_id: (n: number) => `${orders(n)} with no tracking ID`,
    no_account: (n: number) => `${orders(n)} from a shop with no account`,
    differs: (n: number) => `${orders(n)} whose copies differ`,
    not_read: (n: number) => `${pages(n)} left out`,
    packing_list: (n: number) => `packing list ${pages(n)} left out`,
    unknown_page: (n: number) => `${orders(n)} with a page that is no label`,
    no_area: (n: number) => `${orders(n)} with no area read`,
    no_ship_by: (n: number) => `${orders(n)} with no ship-by date read`,
    typed: (n: number) => `${orders(n)} with values given by hand`,
    no_slip: (n: number) => `${orders(n)} with no packing list`,
    split: (n: number) => `${n === 1 ? "label" : "labels"} with the packing list on the next page`,
    total_differs: (n: number) => `${orders(n)} whose packing list total differs`,
    repeats: (n: number) => `${orders(n)} repeated`,
    saved_earlier: (n: number, batches: number[]) => `${orders(n)} saved in batch ${listed(batches)}, left out`,
  } satisfies Record<SummaryKind, (n: number, batches: number[]) => string>,
  fix: "Fix",
  // After *Fix*, until *Read labels*: "1 fixed: read again".
  fixed: (n: number) => `${n} fixed: read again`,
  // The table a row opens: its column heads, and the head of the column only some kinds have.
  columns: { order: "Order ID", file: "File", pages: "Pages" },
  detailHead: {
    not_read: "Why",
    courier_unknown: "Clues",
    typed: "Given",
    unknown_page: "Not a label",
    total_differs: "Total",
    saved_earlier: "Saved in",
  } as Partial<Record<SummaryKind, string>>,
  // A page kept with an order that shows no label.
  unknownPage: (page: number) => `p. ${page}`,
  // Under a row's open table, for the kinds a parse rule puts right: where.
  hint: {
    unknown_page: "Add the shop's packing-list heading in Parse rules, Packing list.",
    no_ship_by: "Add the words printed before the date, and its format, in Parse rules, Ship by.",
  } as Partial<Record<SummaryKind, string>>,
  // "p. 3", "p. 3–5".
  pages: ([first, last]: [number, number]) => (first === last ? `p. ${first}` : `p. ${first}–${last}`),
  // On New batch the pages open the file in the app's viewer at the first: "Open at page 3".
  openAt: (page: number) => `Open at page ${page}`,
  why: {
    packing_list: "Packing list",
    not_a_label: "Not a label",
    no_order_id: "No Order ID",
    other_order: "Another order's page",
  } satisfies Record<PageReason, string>,
  // An order whose clues name no one courier: "Logo J&T Express, tracking ID fits SiCepat"; two logos
  // that disagree, "Logos Anteraja and IDX, …".
  clues: (logos: string[], forms: string[]) =>
    [
      logos.length === 0 ? "No logo" : `${logos.length > 1 ? "Logos" : "Logo"} ${both(logos)}`,
      forms.length === 0 ? "tracking ID fits none" : `tracking ID fits ${either(forms)}`,
    ].join(", "),
  given: { order_id: "Order ID", tracking_id: "Tracking ID", courier: "Courier" },
  totals: (printed: number, sum: number) => `${printed}, its lines add up to ${sum}`,
  batch: (batch: number) => `batch ${batch}`,
  // A Fix's place among its questions: "2 of 5", "Logo 1 of 3".
  step: (at: number, of: number) => `${at} of ${of}`,
  logoStep: (at: number, of: number) => `Logo ${at} of ${of}`,
  close: "Close",
  // *Ignore and continue*, while a problem is left; *Continue* once none is.
  ignore: "Ignore and continue",
  ignoreTitle: "Go on to Sort: the problems left stay as they are",
  continue: "Continue",
  // The pick of the orders whose copies differ, opened by its Fix.
  picksTitle: (n: number) => (n === 1 ? "Which copy of this order is saved?" : `Which copies of these ${count(n, "order", "orders")} are saved?`),
  // The progress of a read again: the files with problems first, then the rest.
  readingFirst: (page: number, pages: number) => `Reading the files with problems: page ${page} of ${pages}`,
  readingRest: (page: number, pages: number) => `Reading the other files: page ${page} of ${pages}`,
};
