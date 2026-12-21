// Typed wrappers around the Tauri commands for the Reminders page. The Rust side sends snake_case
// fields; the interfaces here match it. Each command resolves to the page's lines as they now are, the
// ones not found first, then the newest date first, or rejects with the message to show.

import { invoke } from "@tauri-apps/api/core";
import type { PrintedAt } from "./search";

export interface Reminder {
  order_id: string;
  notes: string;
  place: ReminderPlace;
}

// Where the order is: printed on a date (`at` is `null` when that date's files cannot be read now),
// not found, or not on its date any more, which the page looks for.
export type ReminderPlace =
  | { kind: "found"; day: string; at: PrintedAt | null }
  | { kind: "not_found" }
  | { kind: "not_there" };

export const remindersList = (): Promise<Reminder[]> => invoke("reminders_list");

// **Add**: written at once, *Not found* until its order is looked for.
export const reminderAdd = (orderId: string, notes: string): Promise<Reminder[]> =>
  invoke("reminder_add", { orderId, notes });

// **Save** of the line `was`: another Order ID is *Not found* until it is looked for.
export const reminderEdit = (was: string, orderId: string, notes: string): Promise<Reminder[]> =>
  invoke("reminder_edit", { was, orderId, notes });

export const reminderDelete = (orderId: string): Promise<Reminder[]> => invoke("reminder_delete", { orderId });

// Look for the orders of these reminders through every date, newest first.
export const remindersLook = (orderIds: string[]): Promise<Reminder[]> => invoke("reminders_look", { orderIds });
