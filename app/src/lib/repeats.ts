// The repeated and already saved orders after a read, pure so they are tested without a window: the
// file list's line beside each file that holds a repeat, the copies that print the same and are left
// out, the orders whose copies differ and wait for a pick, the Plan screen's list of the copies left
// out, and the lines of the orders saved today and on the dates before.

import type { EarlierView, FileCheck, ReadResult, RepeatView } from "./api/batch";
import { formatShortDay } from "../dates";
import { texts } from "../texts";

// A repeated order whose copies differ.
export type ChangedOrder = RepeatView & { difference: NonNullable<RepeatView["difference"]> };

// The orders whose copies differ: each waits for the owner's pick.
export const changed = (repeats: RepeatView[]): ChangedOrder[] =>
  repeats.filter((order): order is ChangedOrder => order.difference !== null);

// Every changed order has a copy picked, or none: the batch can go on to the plan.
export const settled = (repeats: RepeatView[]): boolean => changed(repeats).every((order) => order.picked);

// The orders whose copies print the same, and their copies left out by file number, in file order.
export function sameLeftOut(repeats: RepeatView[]): { orders: number; copies: number; byFile: [number, number][] } {
  const same = repeats.filter((order) => order.difference === null);
  const byFile = new Map<number, number>();
  for (const order of same) {
    for (const copy of order.copies.filter((copy) => copy.copy !== order.kept)) {
      byFile.set(copy.file, (byFile.get(copy.file) ?? 0) + 1);
    }
  }
  const files = [...byFile.entries()].sort((a, b) => a[0] - b[0]);
  return { orders: same.length, copies: files.reduce((sum, [, n]) => sum + n, 0), byFile: files };
}

// The Plan screen's list of the copies left out: the order, where the copy is, the copy kept.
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

// Each order saved earlier today that printed the same: "580… · batch 1".
export const savedTodayLines = (read: ReadResult): string[] =>
  read.saved_today.map((order) => texts.repeats.savedTodayOrder(order.order_id, order.batch));

// Each order *Check* found on the dates before: "580… · Mon, 14 Dec, batch 1 · the same label".
export const earlierLines = (earlier: EarlierView[]): string[] =>
  earlier.map((order) => texts.repeats.earlierLine(order.order_id, formatShortDay(order.day), order.batch, order.difference));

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
