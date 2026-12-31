// The dates the screens show, derived from a `2026-10-07` date: not fixed screen texts, so they
// live apart from `texts.ts`.

const weekdayFormat = new Intl.DateTimeFormat("en-GB", { weekday: "short" });
const dayMonthFormat = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short" });
const monthFormat = new Intl.DateTimeFormat("en-GB", { month: "long", year: "numeric" });
const shortMonthFormat = new Intl.DateTimeFormat("en-GB", { month: "short" });

const dateOf = (day: string) => new Date(`${day}T00:00:00`);

// The panel's date rows and the rows' dates elsewhere, "Wed, 7 Oct".
export function formatShortDay(day: string): string {
  const date = dateOf(day);
  return `${weekdayFormat.format(date)}, ${dayMonthFormat.format(date)}`;
}

// A date in a short run of dates, "Thu 17", or with its month, "Thu 17 Dec".
export function formatWeekdayDay(day: string, withMonth = false): string {
  const date = dateOf(day);
  const month = withMonth ? ` ${shortMonthFormat.format(date)}` : "";
  return `${weekdayFormat.format(date)} ${date.getDate()}${month}`;
}

// Some dates, oldest first: three or more days that follow on without a gap as a run, its first and
// last, the others one by one, the month after the last of each month and on both ends of a run
// across two. "Sat 12, Tue 15, Wed 16 Dec",
// "Fri 11 to Thu 17 Dec", "Mon 30 Nov, Tue 1 Dec".
export function formatDayList(days: string[]): string {
  const dayAfter = (day: string) => {
    const date = dateOf(day);
    date.setDate(date.getDate() + 1);
    const two = (n: number) => String(n).padStart(2, "0");
    return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
  };
  const runs: string[][] = [];
  for (const day of [...new Set(days)].sort()) {
    const run = runs[runs.length - 1];
    if (run && dayAfter(run[run.length - 1]) === day) run.push(day);
    else runs.push([day]);
  }
  const pieces = runs.flatMap((run) =>
    run.length >= 3 ? [[run[0], run[run.length - 1]]] : run.map((day) => [day, day]),
  );
  const month = (day: string) => day.slice(0, 7);
  return pieces
    .map(([from, to], i) => {
      const across = month(from) !== month(to);
      const end = formatWeekdayDay(to, across || i === pieces.length - 1 || month(pieces[i + 1][0]) !== month(to));
      return from === to ? end : `${formatWeekdayDay(from, across)} to ${end}`;
    })
    .join(", ");
}

// The Day screen's title, "Wed, 7 Oct 2026".
export function formatDay(day: string): string {
  return `${formatShortDay(day)} ${dateOf(day).getFullYear()}`;
}

// How many days `day` is from `today`: 0 for today, -2 for two days ago.
export function daysFrom(today: string, day: string): number {
  return Math.round((dateOf(day).getTime() - dateOf(today).getTime()) / 86_400_000);
}

// The panel's month headings, "October 2026" (from `2026-10`).
export function formatMonth(key: string): string {
  return monthFormat.format(new Date(`${key}-01T00:00:00`));
}

// Some dates as spans: "24–26 Nov, 28 Nov, 1–3 Dec 2026", or only the first and the last, with how
// many dates there are `between` them, both counted; `null` where the spans name every date.
export interface DateSpans {
  range: string;
  between: number | null;
}

// The dates a cleanup deletes, from `chosen` among `among` (every date that holds those PDFs, in
// any order): each run of dates next to each other in `among` as one span, a date missing from the
// data folder breaking none; more than three spans, the first and the last date.
export function dateSpans(chosen: string[], among: string[]): DateSpans {
  const picked = new Set(chosen);
  const all = [...new Set([...among, ...chosen])].sort();
  const runs: [string, string][] = [];
  let open = false;
  for (const date of all) {
    if (!picked.has(date)) open = false;
    else if (open) runs[runs.length - 1][1] = date;
    else {
      runs.push([date, date]);
      open = true;
    }
  }
  if (runs.length === 0) return { range: "", between: null };
  const year = (day: string) => day.slice(0, 4);
  const oneYear = year(runs[0][0]) === year(runs[runs.length - 1][1]);
  const day = (date: string, withYear: boolean) =>
    `${dayMonthFormat.format(dateOf(date))}${withYear ? ` ${year(date)}` : ""}`;
  const span = ([from, to]: [string, string], withYear: boolean) => {
    if (from === to) return day(from, withYear);
    if (from.slice(0, 7) === to.slice(0, 7)) return `${Number(from.slice(8))}–${day(to, withYear)}`;
    return `${day(from, withYear && year(from) !== year(to))} – ${day(to, withYear)}`;
  };
  if (runs.length > 3) {
    const [first, last] = [runs[0][0], runs[runs.length - 1][1]];
    const between = all.filter((date) => date >= first && date <= last).length;
    return { range: span([first, last], true), between };
  }
  const parts = runs.map((run) => span(run, !oneYear));
  return { range: oneYear ? `${parts.join(", ")} ${year(runs[0][0])}` : parts.join(", "), between: null };
}

// The spans on one line, "2 Sep – 26 Nov 2026 (40 of 58 dates)" where they do not name every date.
export function formatDateRuns(chosen: string[], among: string[]): string {
  const { range, between } = dateSpans(chosen, among);
  return between === null ? range : `${range} (${chosen.length} of ${between} dates)`;
}
