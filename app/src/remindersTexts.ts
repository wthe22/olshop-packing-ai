// The Reminders page's texts, and the reminders' on the Sort and Day screens, part of `texts`
// (`texts.reminders`).

import type { Question } from "./lib/confirm.svelte";
import { formatDay } from "./dates";

export const remindersTexts = {
  title: "Reminders",
  none: "No reminders yet.",
  orderId: "Order ID",
  // The heads: when it was made, and where the order's label is.
  created: "Created",
  label: "Label",
  notes: "Notes",
  // Under the boxes: the dates a reminder is for.
  looksFor: "A reminder looks for its order from the day you add it until 7 days after.",
  // Over the cards: "11 reminders · 2 not found".
  count: (all: number, notFound: number) =>
    [`${all} ${all === 1 ? "reminder" : "reminders"}`, ...(notFound > 0 ? [`${notFound} not found`] : [])].join(" · "),
  add: "Add",
  // Why **Add** and **Save** are off.
  needsOrderId: "Type an Order ID first",
  // Under the two boxes, as that order's line opens for editing.
  listed: (orderId: string) => `${orderId} is already in the list.`,
  notFound: "Not found",
  openDate: (day: string) => `Open ${formatDay(day)}`,
  edit: "Edit",
  save: "Save",
  cancel: "Cancel",
  // The line's ×, read by a screen reader.
  delete: (orderId: string) => `Delete ${orderId}`,
  askDelete: (orderId: string): Question => ({
    title: `Delete the reminder for ${orderId}?`,
    body: "Its notes go with it. Saved labels are not changed.",
    ok: "Delete",
  }),
} as const;
