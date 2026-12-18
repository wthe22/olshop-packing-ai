// The repeated and already saved orders after a read, pure so they are tested without a window: the
// file list's line beside each file that holds a repeat, the copies that print the same and are left
// out, the orders whose copies differ and wait for a pick, the list of the copies left out, and the
// orders found on the dates before, one row each.

import type { EarlierView, FileCheck, ReadResult, RepeatView } from "./api/batch";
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

// The list of the copies left out: the order, where the copy is, the copy kept.
export function leftOutLines(repeats: RepeatView[]): string[] {
  return repeats.flatMap((order) => {
    const kept = order.copies.find((copy) => copy.copy === order.kept);
    return order.copies
      .filter((copy) => copy.copy !== order.kept)
      .map((copy) => {
        if (kept) return texts.repeats.leftOutLine(order.order_id, copy.file, copy.page_start, kept.file, kept.page_start);
        if (order.saved) return texts.repeats.leftOutKept(order.order_id, copy.file, copy.page_start, order.saved.batch);
        return texts.repeats.leftOutNone(order.order_id, copy.file, copy.page_start);
      });
  });
}
// An order *Check* found on the dates before: every date and batch that saved it, newest first, and
// whether one of them saved the same label, a true repeat.
export interface EarlierOrder {
  order_id: string;
  same: boolean;
  saved: EarlierView[];
}

// The orders *Check* found, one each however many dates saved them: the true repeats first, then by
// the newest date that saved them, newest first, then by order ID.
export function earlierOrders(earlier: EarlierView[]): EarlierOrder[] {
  const byOrder = new Map<string, EarlierView[]>();
  for (const view of earlier) {
    const saved = byOrder.get(view.order_id);
    if (saved) saved.push(view);
    else byOrder.set(view.order_id, [view]);
  }
  const newest = (a: EarlierView, b: EarlierView) => b.day.localeCompare(a.day) || a.batch - b.batch;
  return [...byOrder.entries()]
    .map(([order_id, saved]) => ({
      order_id,
      same: saved.some((view) => view.difference === null),
      saved: saved.sort(newest),
    }))
    .sort(
      (a, b) =>
        Number(b.same) - Number(a.same) ||
        newest(a.saved[0], b.saved[0]) ||
        a.order_id.localeCompare(b.order_id, undefined, { numeric: true }),
    );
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
