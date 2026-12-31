// The Reminders page's texts, and the reminders' on the Sort and Day screens, part of `texts`
// (`texts.reminders`).

import type { Question } from "./lib/confirm.svelte";

export const remindersTexts = {
  title: "Reminders",
  none: "No reminders yet.",
  orderId: "Order ID",
  // The heads of the list, and the notes' box.
  orderHead: "Order",
  label: "Label",
  notes: "Notes",
  // What a press on each head sorts by: *Label* by not printed, not found, printed, then the date;
  // *Notes* by when each was added.
  sortByOrder: "Sort by Order ID",
  sortByLabel: "Sort by print status, then date",
  sortByAdded: "Sort by date added",
  // A found order's group PDF, as ticked on the Day screen.
  printed: "Printed",
  notPrinted: "Not printed",
  // For a label that names no courier.
  noCourier: "Unknown courier",
  // The pages of its order in the group PDF.
  pages: (first: number, last: number) => (first === last ? `Page ${first}` : `Pages ${first}–${last}`),
  // Under *Label* for one not found, its last date on the line under: `Tue 13 Oct`.
  lookingUntil: "Looking until",
  stopped: "Stopped looking",
  // The press that opens an order's items.
  details: "Details",
  // The ticks, and what stands over the list while some are on.
  tickAll: "Select all",
  tickOne: (orderId: string) => `Select ${orderId}`,
  selected: (lines: number) => `${lines} selected`,
  // Under the boxes: the dates a reminder is for.
  looksFor: "A reminder looks for its order from the day you add it until 7 days after.",
  // Over the list, by the words the lines use: "11 reminders · 1 not printed · 2 still looking · 1 stopped looking".
  count: (all: number, notPrinted: number, notFound: number, stopped: number) =>
    [
      `${all} ${all === 1 ? "reminder" : "reminders"}`,
      ...(notPrinted > 0 ? [`${notPrinted} not printed`] : []),
      ...(notFound > 0 ? [`${notFound} still looking`] : []),
      ...(stopped > 0 ? [`${stopped} stopped looking`] : []),
    ].join(" · "),
  add: "Add",
  // Why **Add** is off.
  needsOrderId: "Type an Order ID first",
  // Under the two boxes, the cursor in that order's notes.
  listed: (orderId: string) => `${orderId} is already in the list.`,
  notFound: "Not found",
  openDate: "Open this date",
  delete: "Delete",
  // The same button, read by a screen reader.
  deleteOne: (orderId: string) => `Delete ${orderId}`,
  askDelete: (orderId: string): Question => ({
    title: `Delete the reminder for ${orderId}?`,
    body: "Notes will be deleted.",
    warning: true,
    ok: "Delete",
  }),
  askDeleteMany: (lines: number): Question => ({
    title: `Delete ${lines} reminders?`,
    body: "Notes will be deleted.",
    warning: true,
    ok: "Delete",
  }),
} as const;
