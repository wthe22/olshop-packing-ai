// The repeated and already saved orders after a read, pure so they are tested without a window: the
// copies that print the same and are left out, the orders whose copies differ and wait for a pick, the
// table of the copies left out, and the orders found on the dates before, one row each.

import type { InputFile } from "./inputView";
import type { Difference, EarlierView, RepeatView } from "./api/batch";
import { formatDayList } from "../dates";
import { texts } from "../texts";

// A repeated order whose copies differ.
export type ChangedOrder = RepeatView & { difference: NonNullable<RepeatView["difference"]> };

// The orders whose copies differ: each waits for the owner's pick.
export const changed = (repeats: RepeatView[]): ChangedOrder[] =>
  repeats.filter((order): order is ChangedOrder => order.difference !== null);

// The orders with copies left out as repeats, as the read's warning counts them: every repeated order
// but one that keeps its earlier batch's copy, whose copies are left out as saved earlier. An order
// still waiting for its pick is among them with its first copy kept, as it is saved if ignored.
export const leftAsRepeats = (repeats: RepeatView[]): RepeatView[] =>
  repeats.filter((order) => order.kept !== null || order.saved === null);

// A copy left out, a row of its table: the order, the copy's file and pages, and the copy kept, by its
// file and first page, or the batch of the date that saved the order, or none. `gone`: the copy's file
// was taken off the list since the read.
export interface LeftOutRow {
  order_id: string;
  file: string;
  gone?: boolean;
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

// The copies left out after a read. `names`: the read's input PDFs, a copy's `file` counting them from 1;
// `gone`: the files taken off since, by their place in the read (from 0).
export function leftOutRows(repeats: RepeatView[], names: string[], gone: number[] = []): LeftOutRow[] {
  return repeats.flatMap((order) => {
    const kept = order.copies.find((copy) => copy.copy === order.kept);
    return order.copies
      .filter((copy) => copy.copy !== order.kept)
      .map((copy) => ({
        order_id: order.order_id,
        file: names[copy.file - 1],
        gone: gone.includes(copy.file - 1),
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
// the same, or what differs and on which dates; the input PDF that holds it now, and its pages there.
export interface EarlierOrder {
  order_id: string;
  same: boolean;
  saved: string;
  label: string;
  file: InputFile;
  firstPage: number;
  pages: string;
}

// The orders *Check* found, one row each however many dates saved them: the true repeats first, then
// as they lie in the input PDFs, a file at a time and page by page.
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
      return { order_id, same, views, days, at: views[0] };
    })
    .sort(
      (a, b) =>
        Number(b.same) - Number(a.same) ||
        a.at.file.path.localeCompare(b.at.file.path, undefined, { numeric: true }) ||
        a.at.page_start - b.at.page_start,
    )
    .map(({ order_id, same, views, days, at }) => ({
      order_id,
      same,
      saved: formatDayList(days),
      label: same ? texts.repeats.earlierSame : differsOn(views, days),
      file: at.file,
      firstPage: at.page_start,
      pages: texts.repeats.pages(at.page_start, at.page_end),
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
