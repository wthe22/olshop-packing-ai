// The Stats page's texts, part of `texts` (`texts.range`): the figures of several dates, opened
// from the title bar (range-summary.md).

import { count } from "./count";
import { formatDay, formatShortDay } from "./dates";
import type { SummaryPreset } from "./lib/summaryRange";

const dayMonth = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short" });
const monthYear = new Intl.DateTimeFormat("en-GB", { month: "short", year: "numeric" });
const dateOf = (day: string) => new Date(`${day}T00:00:00`);

export const rangeTexts = {
  title: "Stats",
  // The dates summed: ranges that end today, this month or the last, a range of the owner's own, or
  // every date.
  dates: "Dates",
  presets: {
    week: "Last 7 days",
    month: "Last 30 days",
    "this-month": "This month",
    "last-month": "Last month",
    all: "All dates",
    custom: "Custom",
  } satisfies Record<SummaryPreset, string>,
  rangeTo: "to",
  rangeFrom: "First date",
  rangeUntil: "Last date",
  account: "Account",
  allAccounts: "All accounts",
  // The dates the summary covers, its title: `Tue, 1 Dec – Mon, 7 Dec 2026`, a year on each end when
  // they differ, one date alone.
  span: (from: string, to: string) =>
    from === to
      ? formatDay(from)
      : `${from.slice(0, 4) === to.slice(0, 4) ? formatShortDay(from) : formatDay(from)} – ${formatDay(to)}`,
  reading: (done: number, all: number) => (all === 0 ? "Reading the dates" : `Reading the dates: date ${done} of ${all}`),
  cancel: "Cancel",
  cancelled: "Reading cancelled",
  none: "No saved orders on these dates.",
  // The name the save dialog offers: `2026-12-01 to 2026-12-07 Stats - Toko Alfa.pdf`.
  fileName: (from: string, to: string, account: string | null) =>
    `${from} to ${to} Stats${account === null ? "" : ` - ${account}`}.pdf`,
  // Why **Save to PDF** is greyed: the dates are being read, the reading was cancelled or failed, or
  // there is nothing to save.
  saveWaits: {
    reading: "Wait until the dates are read",
    unread: "The dates have not been read. Choose them again",
    none: "No saved orders on these dates",
  },
  // The orders per day as a chart or a table.
  views: { chart: "Chart", table: "Table" },
  view: "Show as",
  columns: { date: "Date", batches: "Batches", orders: "Orders", units: "Units" },
  // A long span's columns hold a week (from its Monday) or a month each, named at the card's head.
  perWeek: "each column is a week's total",
  perMonth: "each column is a month's total",
  // Under a column: `7 Dec`, a week's Monday the same way, a month as `Dec 2026`.
  dayLabel: (day: string) => dayMonth.format(dateOf(day)),
  monthLabel: (day: string) => monthYear.format(dateOf(day)),
  // A column's tooltip: its dates (`span`), then its counts.
  dayTip: (orders: number, units: number, batches: number) =>
    orders === 0
      ? "No orders"
      : `${count(orders, "order", "orders")} · ${count(units, "unit", "units")} · ${count(batches, "batch", "batches")}`,
  openDate: "Click to open",
  openTitle: "Open this date",
};
