// The dates the Summary page covers: a range that ends today, this month or the last, a range of
// the owner's own, or every date. Pure, so the choices are tested as a table.

import { shiftDay, type DateRange } from "./searchRange";

export type SummaryPreset = "week" | "month" | "this-month" | "last-month" | "all" | "custom";

// The choices in the order shown; the first is the default.
export const SUMMARY_PRESETS: SummaryPreset[] = ["week", "month", "this-month", "last-month", "all", "custom"];

// The first day of `day`'s month.
const monthStart = (day: string) => `${day.slice(0, 7)}-01`;

// The range a choice stands for, or `null` for every date. *Custom* keeps the range shown.
export function summaryRange(preset: SummaryPreset, today: string, shown: DateRange): DateRange | null {
  switch (preset) {
    case "week":
      return { from: shiftDay(today, -6), to: today };
    case "month":
      return { from: shiftDay(today, -29), to: today };
    case "this-month":
      return { from: monthStart(today), to: today };
    case "last-month": {
      const end = shiftDay(monthStart(today), -1);
      return { from: monthStart(end), to: end };
    }
    case "all":
      return null;
    case "custom":
      return shown;
  }
}
