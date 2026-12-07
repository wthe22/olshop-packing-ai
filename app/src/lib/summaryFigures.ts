// The figures at the top of a summary: its totals as a few large numbers, each with a line under
// it. Pure, so they are tested as a table.

import { texts } from "../texts";
import type { DayRow, Totals } from "./api/summary";

export interface Figure {
  label: string;
  value: string;
  note: string | null;
}

const words = () => texts.summary.figures;

// `1,284`.
export const grouped = (n: number) => n.toLocaleString("en-US");

// A share of a whole as one decimal (`1.6`), a whole number from 10 up.
const ratio = (n: number, of: number) => {
  const value = n / of;
  return value >= 10 ? grouped(Math.round(value)) : value.toFixed(1);
};

function orders(totals: Totals, note: string | null): Figure {
  return { label: words().orders, value: grouped(totals.orders), note };
}

function units(totals: Totals): Figure {
  const note = totals.orders === 0 ? null : words().perOrder(ratio(totals.units, totals.orders));
  return { label: words().units, value: grouped(totals.units), note };
}

const groups = (totals: Totals): Figure => ({ label: words().groups, value: grouped(totals.groups), note: null });

// A batch's summary: its orders, units and group PDFs.
export function batchFigures(totals: Totals): Figure[] {
  return [orders(totals, null), units(totals), groups(totals)];
}

// A date's summary: its orders and the batches that hold them, its units and group PDFs.
export function dayFigures(totals: Totals): Figure[] {
  return [orders(totals, words().inBatches(totals.batches)), units(totals), groups(totals)];
}

// A summary of several dates: its orders, its units, the dates with an order of the `dates` it spans,
// and the orders on such a date with the busiest one.
export function rangeFigures(totals: Totals, days: DayRow[], dates: number): Figure[] {
  const busiest = days.reduce<DayRow | null>((most, day) => (most && most.orders >= day.orders ? most : day), null);
  return [
    orders(totals, words().inBatches(totals.batches)),
    units(totals),
    { label: words().days, value: grouped(days.length), note: words().daysOf(dates) },
    {
      label: words().perDay,
      value: days.length === 0 ? "0" : ratio(totals.orders, days.length),
      note: busiest && words().busiest(grouped(busiest.orders), busiest.date),
    },
  ];
}
