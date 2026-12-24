// The Reminders page's texts, and the reminders' on the Sort and Day screens, part of `texts`
// (`texts.reminders`).

import type { Question } from "./lib/confirm.svelte";
import { formatDay } from "./dates";

export const remindersTexts = {
  title: "Reminders",
  none: "No reminders yet.",
  orderId: "Order ID",
  // The heads: when it was made; when its label was saved, and where it is.
  created: "Created",
  found: "Found",
  label: "Label",
  notes: "Notes",
  // Under the boxes: the dates a reminder is for.
  looksFor: "A reminder looks for its order from the day you add it until 7 days after.",
  // Over the list: "11 reminders · 2 not found".
  count: (all: number, notFound: number) =>
    [`${all} ${all === 1 ? "reminder" : "reminders"}`, ...(notFound > 0 ? [`${notFound} not found`] : [])].join(" · "),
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
} as const;
