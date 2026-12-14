// The Repeated orders screen's choices and the file list's repeat marks, pure so they are tested
// without a window: the choices the back end holds, read from its view, and one changed — a card's
// choice clears that card's orders chosen by hand; an order's radio sets its copy by hand.

import type { ChoiceView, FileCheck, RepeatChoices, RepeatsView } from "./api/batch";
import { texts } from "../texts";

export function choicesOf(view: RepeatsView): RepeatChoices {
  return {
    groups: view.groups.map((group) => ({ group: group.number, choice: group.choice })),
    by_hand: view.groups.flatMap((group) =>
      group.orders.filter((order) => order.by_hand).map((order) => ({ order_id: order.order_id, copy: order.kept })),
    ),
  };
}

export function withGroupChoice(view: RepeatsView, number: number, choice: ChoiceView): RepeatChoices {
  const now = choicesOf(view);
  const group = view.groups.find((item) => item.number === number);
  const own = new Set(group?.orders.map((order) => order.order_id) ?? []);
  return {
    groups: now.groups.map((item) => (item.group === number ? { group: number, choice } : item)),
    by_hand: now.by_hand.filter((order) => !own.has(order.order_id)),
  };
}

export function withCopy(view: RepeatsView, orderId: string, copy: number | null): RepeatChoices {
  const now = choicesOf(view);
  return {
    groups: now.groups,
    by_hand: [...now.by_hand.filter((order) => order.order_id !== orderId), { order_id: orderId, copy }],
  };
}

export function sameChoice(a: ChoiceView, b: ChoiceView): boolean {
  return a.kind === b.kind && (a.kind !== "take_out" || b.kind !== "take_out" || a.file === b.file);
}

// The Plan screen's list of the copies left out: the order, where the copy is, the copy kept.
export function leftOutLines(view: RepeatsView): string[] {
  return view.groups.flatMap((group) =>
    group.orders.flatMap((order) => {
      const kept = order.copies.find((copy) => copy.copy === order.kept);
      return order.copies
        .filter((copy) => copy.copy !== order.kept)
        .map((copy) =>
          kept
            ? texts.repeats.leftOutLine(order.order_id, copy.file, copy.page_start, kept.file, kept.page_start)
            : texts.repeats.leftOutNone(order.order_id, copy.file, copy.page_start),
        );
    }),
  );
}

// The file list's chip for each file that holds a repeat, by its path: its group and how many of
// its orders are also in which other files. `read` is the paths the repeats were read from, in
// reading order. The list may have changed since: a repeat stays while two of its copies are in
// files still listed, and the files are numbered and grouped as the list now stands, the groups
// numbered by their first file, as the next read would find them.
export function fileChips(
  view: RepeatsView,
  read: string[],
  listed: FileCheck[],
): Map<string, { chip: string; line: string }> {
  const at = new Map(listed.map((file, index) => [file.path, index + 1]));
  // Each repeated order by the files of its copies, as the list numbers them now.
  const repeats = view.groups
    .flatMap((group) => group.orders)
    .map((order) => order.copies.flatMap((copy) => at.get(read[copy.file - 1]) ?? []))
    .filter((files) => files.length > 1);
  // The files a repeat joins, each set ending up with every file joined to it.
  let groups: Set<number>[] = [];
  for (const files of repeats) {
    const joined = groups.filter((group) => files.some((file) => group.has(file)));
    groups = [...groups.filter((group) => !joined.includes(group)), new Set([...files, ...joined.flatMap((group) => [...group])])];
  }
  groups.sort((a, b) => Math.min(...a) - Math.min(...b));
  const chips = new Map<string, { chip: string; line: string }>();
  groups.forEach((group, index) => {
    for (const file of group) {
      const own = repeats.filter((files) => files.includes(file));
      const others = [...new Set(own.flat())].filter((other) => other !== file).sort((a, b) => a - b);
      chips.set(listed[file - 1].path, {
        chip: texts.repeats.chip(index + 1),
        line: texts.repeats.alsoIn(own.length, others),
      });
    }
  });
  return chips;
}
