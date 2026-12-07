// The scales of the orders-per-day chart: the span's dates in columns (a date each, or a week or a
// month each when the dates are too many for the width), the value axis in round steps, and which
// columns carry a label. Pure, so they are tested as tables.

import type { DayRow } from "./api/summary";
import { shiftDay } from "./searchRange";

// What one column holds: a date, a week from its Monday, or a month.
export type Step = "day" | "week" | "month";

// One column: the first and the last date of the span it holds, and their counts.
export interface Column {
  date: string;
  last: string;
  orders: number;
  units: number;
  batches: number;
}

// The narrowest column the chart draws, gap included, in pixels.
export const MIN_COLUMN = 4;

const dateOf = (day: string) => new Date(`${day}T00:00:00`);
const DAY_MS = 86_400_000;

// The dates from `from` to `to`, both counted.
export const daysIn = (from: string, to: string) =>
  Math.round((dateOf(to).getTime() - dateOf(from).getTime()) / DAY_MS) + 1;

// The Monday of `day`'s week.
export const mondayOf = (day: string) => shiftDay(day, -((dateOf(day).getDay() + 6) % 7));

const monthOf = (day: string) => `${day.slice(0, 7)}-01`;

const monthsIn = (from: string, to: string) =>
  (Number(to.slice(0, 4)) - Number(from.slice(0, 4))) * 12 + Number(to.slice(5, 7)) - Number(from.slice(5, 7)) + 1;

// What a column holds so that every column is at least `MIN_COLUMN` wide in `width`: a date while
// they fit, else a week, else a month.
export function stepFor(from: string, to: string, width: number): Step {
  const room = Math.max(1, Math.floor(width / MIN_COLUMN));
  const days = daysIn(from, to);
  if (days <= room) return "day";
  if (Math.ceil(days / 7) + 1 <= room) return "week";
  return "month";
}

// The span's columns, oldest first, each date's row added into its column; a column without an
// order counts 0.
export function columns(from: string, to: string, rows: DayRow[], step: Step): Column[] {
  const byDate = new Map(rows.map((row) => [row.date, row]));
  const startOf = step === "day" ? (day: string) => day : step === "week" ? mondayOf : monthOf;
  const list: Column[] = [];
  let key = "";
  for (let date = from; date <= to; date = shiftDay(date, 1)) {
    const start = startOf(date);
    if (start !== key || list.length === 0) {
      key = start;
      list.push({ date, last: date, orders: 0, units: 0, batches: 0 });
    }
    const column = list[list.length - 1];
    column.last = date;
    const row = byDate.get(date);
    if (row) {
      column.orders += row.orders;
      column.units += row.units;
      column.batches += row.batches;
    }
  }
  return list;
}

// The value axis from 0 to at least `max` in three to five round steps (1, 2, 2.5 or 5 of a power
// of ten, whole numbers only).
export function niceTicks(max: number): number[] {
  const rough = Math.max(1, max) / 4;
  const power = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 2.5, 5, 10].map((m) => m * power).find((s) => s >= rough) ?? 10 * power;
  const whole = Math.max(1, Math.ceil(step));
  const ticks = [0];
  while (ticks[ticks.length - 1] < max) ticks.push(ticks[ticks.length - 1] + whole);
  if (ticks.length === 1) ticks.push(whole);
  return ticks;
}

// Every how many columns a label is drawn so that labels `labelWidth` wide fit in `width`.
export function labelEvery(columns: number, width: number, labelWidth: number): number {
  const room = Math.max(1, Math.floor(width / labelWidth));
  return Math.max(1, Math.ceil(columns / room));
}

// The first column with the most orders, or `null` when no column has one.
export function busiest(list: Column[]): number | null {
  let most: number | null = null;
  list.forEach((column, index) => {
    if (column.orders > 0 && (most === null || column.orders > list[most].orders)) most = index;
  });
  return most;
}
