// The Reminders page's texts, and the reminders' on the Sort and Day screens, part of `texts`
// (`texts.reminders`).

import type { Question } from "./lib/confirm.svelte";
import { formatDay } from "./dates";

export const remindersTexts = {
  title: "Reminders",
  none: "No reminders yet.",
  orderId: "Order ID",
  // The column that says where the order is.
  order: "Order",
  notes: "Notes",
  add: "Add",
  // Why **Add** and **Save** are off.
  needsOrderId: "Type an Order ID first",
  // Under the two boxes, as that order's line opens for editing.
  listed: (orderId: string) => `${orderId} is already in the list.`,
  found: "Found",
  notFound: "Not found",
  openDate: (day: string) => `Open ${formatDay(day)}`,
  // The pages of the order in its group PDF: "p. 41", "p. 5–6".
  pages: (first: number, last: number) => (first === last ? `p. ${first}` : `p. ${first}–${last}`),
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
