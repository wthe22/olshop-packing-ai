// A list of dates by month, pure so the folding rule is tested without a window: newest month
// first, and only the month of the open date and the current month start open. The side panel and
// an account's dates both fold this way.

export interface Month<T extends { date: string }> {
  // `2026-10`.
  key: string;
  rows: T[];
  startsOpen: boolean;
}

// The month of a date: `2026-10` of `2026-10-07`.
export const monthOf = (date: string) => date.slice(0, 7);

export function months<T extends { date: string }>(
  dates: T[],
  openDay: string,
  today: string,
): Month<T>[] {
  const list: Month<T>[] = [];
  for (const row of dates) {
    const key = monthOf(row.date);
    const last = list[list.length - 1];
    if (last?.key === key) {
      last.rows.push(row);
    } else {
      list.push({
        key,
        rows: [row],
        startsOpen: key === monthOf(openDay) || key === monthOf(today),
      });
    }
  }
  return list;
}

// The panel's dates in two: today, which is always listed, with any date after it, and the days before.
export function aroundToday<T extends { date: string }>(dates: T[], today: string): { now: T[]; past: T[] } {
  return { now: dates.filter((row) => row.date >= today), past: dates.filter((row) => row.date < today) };
}
