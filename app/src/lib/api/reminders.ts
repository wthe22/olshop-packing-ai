// Typed wrappers around the Tauri commands for the Reminders page. The Rust side sends snake_case
// fields; the interfaces here match it. Each command resolves to the page's lines as they now are, in the
// order they were added, or rejects with the message to show.

import { invoke } from "@tauri-apps/api/core";
import type { SearchRow } from "./search";

export interface Reminder {
  order_id: string;
  // `2026-10-07T14:26:00+07:00`; `null` when it was made by a version that kept none.
  create_time: string | null;
  // The last date its order is looked for on, `2026-10-14`; `null` with no `create_time`.
  until: string | null;
  notes: string;
  place: ReminderPlace;
}

// A found order: what Search shows of it, and whether its group PDF is ticked *Printed*.
export type ReminderOrder = SearchRow & { printed: boolean };

// Where the order is: printed on a date (`order` is `null` when that date's files cannot be read
// now), not found, or not on its date any more, which the page looks for.
export type ReminderPlace =
  | { kind: "found"; day: string; order: ReminderOrder | null }
  | { kind: "not_found" }
  | { kind: "not_there" };

export const remindersList = (): Promise<Reminder[]> => invoke("reminders_list");

// **Add**: written at once, *Not found* until its order is looked for.
export const reminderAdd = (orderId: string, notes: string): Promise<Reminder[]> =>
  invoke("reminder_add", { orderId, notes });

// The notes typed in a line.
export const reminderSetNotes = (orderId: string, notes: string): Promise<Reminder[]> =>
  invoke("reminder_set_notes", { orderId, notes });

// **Delete**, one reminder or the ticked ones.
export const reminderDelete = (orderIds: string[]): Promise<Reminder[]> => invoke("reminder_delete", { orderIds });

// Look for the orders of these reminders on the dates each is for, newest first.
export const remindersLook = (orderIds: string[]): Promise<Reminder[]> => invoke("reminders_look", { orderIds });
