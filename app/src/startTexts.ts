// The words of the question at start when dates of the data folder still keep a journal, and of
// read-only mode (start.md, *Dates with a journal* and *Read-only*).

import { count } from "./count";

export const startTexts = {
  title: "Dates of an older Packing",
  // "3 dates are in the format of v0.8.0-beta.4 and older. ..."
  explain: (dates: number) =>
    `${count(dates, "date", "dates")} ${dates === 1 ? "is" : "are"} in the format of v0.8.0-beta.4 and older. Close Packing and run tools/migrate-journal.py convert on the data folder; until then ${dates === 1 ? "it is" : "they are"} read-only.`,
  open: "Open",
  readOnly: "Open read-only",
  // The title bar's mark and the Day screen's line in read-only mode.
  pill: "Read-only",
  dayLine: "Read-only: this copy changes nothing in the data folder.",
};
