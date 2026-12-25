// The order of the reminders' lines, by the head clicked (ui/reminders.md).

import type { Reminder } from "./api/reminders";
import type { Sort } from "./api/summary";

export type ReminderKey = "order_id" | "created" | "found";

// The ones found and not printed first, then the ones not found, then the newest date.
export const FIRST_ORDER: Sort<ReminderKey> = { key: "found", direction: "descending" };

const text = (a: string, b: string) => a.localeCompare(b, "en", { sensitivity: "base", numeric: true });
const orderOf = (row: Reminder) => (row.place.kind === "found" ? row.place.order : null);

// A found one's date. One not found is still to come, after every date (`~`), and after that the one
// found and not printed, which is the one to act on (`~~`).
const rank = (row: Reminder) => {
  if (row.place.kind !== "found") return "~";
  return orderOf(row)?.printed === false ? `~~${row.place.day}` : row.place.day;
};

const compare: Record<ReminderKey, (a: Reminder, b: Reminder) => number> = {
  order_id: (a, b) => text(a.order_id, b.order_id),
  created: (a, b) => Date.parse(a.create_time ?? "1970-01-01") - Date.parse(b.create_time ?? "1970-01-01"),
  found: (a, b) => (rank(a) < rank(b) ? -1 : rank(a) > rank(b) ? 1 : 0),
};

// The lines in `sort`. By when they were found, both ways: those of one date stand by group and page, as they are printed,
// and those with none by when they were made, the newest first.
export function ordered(rows: Reminder[], sort: Sort<ReminderKey>): Reminder[] {
  const turn = sort.direction === "ascending" ? 1 : -1;
  return [...rows].sort((a, b) => {
    const by = turn * compare[sort.key](a, b);
    if (by !== 0 || sort.key !== "found") return by;
    const [one, other] = [orderOf(a), orderOf(b)];
    if (!one || !other) return compare.created(b, a);
    return text(one.group, other.group) || one.first_page - other.first_page;
  });
}
