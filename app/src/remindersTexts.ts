// The Reminders page's texts, and the reminders' on the Sort and Day screens, part of `texts`
// (`texts.reminders`).

import type { Question } from "./lib/confirm.svelte";
import { formatDay } from "./dates";

export const remindersTexts = {
  title: "Reminders",
  none: "No reminders yet.",
  orderId: "Order ID",
  // The heads: when it was made; when its label was saved. And the notes' box.
  created: "Created",
  found: "Found",
  notes: "Notes",
  // A found order's group PDF, as ticked on the Day screen.
  printed: "✓ Printed",
  notPrinted: "Not printed",
  // Before the date and time its batch was saved, and for a label that names no courier.
  foundAt: "found",
  noCourier: "Unknown courier",
  // Before the date and time it was made.
  createdAt: "created",
  // Under *Not found* and *Stopped looking*: its last date, `Tue 13 Oct`.
  lookingUntil: (day: string) => `looking until ${day}`,
  stopped: "Stopped looking",
  notFoundBy: (day: string) => `not found by ${day}`,
  // The press that opens an order's items.
  items: (items: number) => `${items} ${items === 1 ? "item" : "items"}`,
  shipBy: (day: string) => `ship by ${day}`,
  // The ticks, and what stands over the list while some are on.
  tickAll: "Tick all reminders",
  tickOne: (orderId: string) => `Tick ${orderId}`,
  selected: (lines: number) => `${lines} selected`,
  // Under the boxes: the dates a reminder is for.
  looksFor: "A reminder looks for its order from the day you add it until 7 days after.",
  // Over the list, by the words the lines use: "11 reminders · 1 not printed · 2 not found · 1 stopped looking".
  count: (all: number, notPrinted: number, notFound: number, stopped: number) =>
    [
      `${all} ${all === 1 ? "reminder" : "reminders"}`,
      ...(notPrinted > 0 ? [`${notPrinted} not printed`] : []),
      ...(notFound > 0 ? [`${notFound} not found`] : []),
      ...(stopped > 0 ? [`${stopped} stopped looking`] : []),
    ].join(" · "),
  add: "Add",
  // Why **Add** is off.
  needsOrderId: "Type an Order ID first",
  // Under the two boxes, the cursor in that order's notes.
  listed: (orderId: string) => `${orderId} is already in the list.`,
  notFound: "Not found",
  openDate: (day: string) => `Open ${formatDay(day)}`,
  delete: "Delete",
  // The same button, read by a screen reader.
  deleteOne: (orderId: string) => `Delete ${orderId}`,
  askDelete: (orderId: string): Question => ({
    title: `Delete the reminder for ${orderId}?`,
    body: "Its notes go with it. Saved labels are not changed.",
    warning: true,
    ok: "Delete",
  }),
  askDeleteMany: (lines: number): Question => ({
    title: `Delete ${lines} reminders?`,
    body: "Their notes go with them. Saved labels are not changed.",
    warning: true,
    ok: "Delete",
  }),
} as const;
