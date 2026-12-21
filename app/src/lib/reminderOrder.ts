// The order of the reminders' lines, by the head clicked (ui/reminders.md).

import type { Reminder } from "./api/reminders";
import type { Sort } from "./api/summary";

export type ReminderKey = "order_id" | "created" | "found";

// The ones not found first, then the newest date.
export const FIRST_ORDER: Sort<ReminderKey> = { key: "found", direction: "descending" };

const text = (a: string, b: string) => a.localeCompare(b, "en", { sensitivity: "base", numeric: true });
// A label's date; one not found is still to come, after every date.
const labelDay = (row: Reminder) => (row.place.kind === "found" ? row.place.day : "~");
const printed = (row: Reminder) => (row.place.kind === "found" ? row.place.at : null);

const compare: Record<ReminderKey, (a: Reminder, b: Reminder) => number> = {
  order_id: (a, b) => text(a.order_id, b.order_id),
  created: (a, b) => Date.parse(a.create_time ?? "1970-01-01") - Date.parse(b.create_time ?? "1970-01-01"),
  found: (a, b) => (labelDay(a) < labelDay(b) ? -1 : labelDay(a) > labelDay(b) ? 1 : 0),
};

// The lines in `sort`. By when they were found, both ways: those of one date stand by group and page, as they are printed,
// and those with none by when they were made, the newest first.
export function ordered(rows: Reminder[], sort: Sort<ReminderKey>): Reminder[] {
  const turn = sort.direction === "ascending" ? 1 : -1;
  return [...rows].sort((a, b) => {
    const by = turn * compare[sort.key](a, b);
    if (by !== 0 || sort.key !== "found") return by;
    const [one, other] = [printed(a), printed(b)];
    if (!one || !other) return compare.created(b, a);
    return text(one.group, other.group) || one.first_page - other.first_page;
  });
}
