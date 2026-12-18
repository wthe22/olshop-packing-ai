// The repeated and already saved orders after a read, pure so they are tested without a window: the
// file list's line beside each file that holds a repeat, the copies that print the same and are left
// out, the orders whose copies differ and wait for a pick, the table of the copies left out, and the
// orders found on the dates before, one row each.

import type { Difference, EarlierView, FileCheck, RepeatView } from "./api/batch";
import { formatDayList } from "../dates";
import { texts } from "../texts";

// A repeated order whose copies differ.
export type ChangedOrder = RepeatView & { difference: NonNullable<RepeatView["difference"]> };

// The orders whose copies differ: each waits for the owner's pick.
export const changed = (repeats: RepeatView[]): ChangedOrder[] =>
  repeats.filter((order): order is ChangedOrder => order.difference !== null);

// Every changed order has a copy picked, or none: the batch can go on to the plan.
export const settled = (repeats: RepeatView[]): boolean => changed(repeats).every((order) => order.picked);

// The orders whose copies print the same: the first copy kept, the others left out.
export const same = (repeats: RepeatView[]): RepeatView[] => repeats.filter((order) => order.difference === null);

// A copy left out, a row of its table: the order, the copy's file and pages, and the copy kept, by its
// file and first page, or the batch of the date that saved the order, or none.
export interface LeftOutRow {
  order_id: string;
  file: string;
  start: number;
  end: number;
  kept: { file: string; page: number } | { batch: number } | null;
}

// A run of pages in no copy, on a Day card: its file, its pages and why.
export interface PagesRow {
  file: string;
  start: number;
  end: number;
  why: string;
}

// The copies left out after a read. `names`: the read's input PDFs, a copy's `file` counting them from 1.
export function leftOutRows(repeats: RepeatView[], names: string[]): LeftOutRow[] {
  return repeats.flatMap((order) => {
    const kept = order.copies.find((copy) => copy.copy === order.kept);
    return order.copies
      .filter((copy) => copy.copy !== order.kept)
      .map((copy) => ({
        order_id: order.order_id,
        file: names[copy.file - 1],
        start: copy.page_start,
        end: copy.page_end,
        kept: kept
          ? { file: names[kept.file - 1], page: kept.page_start }
          : order.saved
            ? { batch: order.saved.batch }
            : null,
      }));
  });
}

// An order *Check* found on the dates before, as its row: whether every date saved the same label
// as this batch's, a true repeat that risks shipping twice; the dates that saved it; its label there:
// the same, or what differs and on which dates.
export interface EarlierOrder {
  order_id: string;
  same: boolean;
  saved: string;
  label: string;
}

// The orders *Check* found, one row each however many dates saved them: the true repeats first, then
// by the newest date that saved them, newest first, then by order ID.
export function earlierOrders(earlier: EarlierView[]): EarlierOrder[] {
  const byOrder = new Map<string, EarlierView[]>();
  for (const view of earlier) {
    const saved = byOrder.get(view.order_id);
    if (saved) saved.push(view);
    else byOrder.set(view.order_id, [view]);
  }
  return [...byOrder.entries()]
    .map(([order_id, views]) => {
      const days = [...new Set(views.map((view) => view.day))].sort();
      const same = views.every((view) => view.difference === null);
      return { order_id, same, newest: days[days.length - 1], views, days };
    })
    .sort(
      (a, b) =>
        Number(b.same) - Number(a.same) ||
        b.newest.localeCompare(a.newest) ||
        a.order_id.localeCompare(b.order_id, undefined, { numeric: true }),
    )
    .map(({ order_id, same, views, days }) => ({
      order_id,
      same,
      saved: formatDayList(days),
      label: same ? texts.repeats.earlierSame : differsOn(views, days),
    }));
}

// What differs, each with its dates when more than one date saved the order: "Tracking ID differs on
// Thu 17 Dec".
function differsOn(views: EarlierView[], days: string[]): string {
  const words = texts.repeats;
  const byWhat = new Map<Difference, string[]>();
  for (const view of views) {
    if (view.difference === null) continue;
    byWhat.set(view.difference, [...(byWhat.get(view.difference) ?? []), view.day]);
  }
  return [...byWhat.entries()]
    .map(([what, on]) => {
      if (days.length === 1) return words.earlierDiffers(what, null);
      if (new Set(on).size === days.length) return words.earlierDiffers(what, words.earlierEvery);
      return words.earlierDiffers(what, formatDayList(on));
    })
    .join(" · ");
}

// The file list's line beside each file that holds a repeat, by its path: how many of its orders
// are also in which other files. `read` is the paths the repeats were read from, in reading order.
// The list may have changed since: a repeat stays while two of its copies are in files still
// listed, and the files are numbered as the list now stands.
export function fileLines(repeats: RepeatView[], read: string[], listed: FileCheck[]): Map<string, string> {
  const at = new Map(listed.map((file, index) => [file.path, index + 1]));
  // Each repeated order by the files of its copies, as the list numbers them now.
  const files = repeats
    .map((order) => order.copies.flatMap((copy) => at.get(read[copy.file - 1]) ?? []))
    .filter((numbers) => numbers.length > 1);
  const lines = new Map<string, string>();
  listed.forEach((file, index) => {
    const own = files.filter((numbers) => numbers.includes(index + 1));
    if (own.length === 0) return;
    const others = [...new Set(own.flat())].filter((other) => other !== index + 1).sort((a, b) => a - b);
    lines.set(file.path, texts.repeats.alsoIn(own.length, others));
  });
  return lines;
}
