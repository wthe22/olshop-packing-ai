// The words of the start when the data folder cannot be opened as usual, and of read-only mode
// (start.md, *Read-only*).

export const startTexts = {
  // The dates saved by an older schema of the same major number, asked about before any date opens: a
  // line why and a general note, the plain changes and the dates behind *Details*.
  migration: {
    title: "Some dates are in an older format",
    why: (count: number) =>
      count === 1
        ? "1 date was saved by an older version. Migrate it to make it compatible with this version."
        : `${count} dates were saved by an older version. Migrate them to make them compatible with this version.`,
    note: (count: number) =>
      `Note: after migrating, older versions of Packing may not be able to open or change ${count === 1 ? "it" : "them"}.`,
    left: (count: number) =>
      count === 1
        ? "1 date could not be migrated and stays as it is."
        : `${count} dates could not be migrated and stay as they are.`,
    details: "Details",
    whatChanges: "What changes",
    dates: "Dates",
    // A date's `day.toml` from the schema it names to the one this version writes: "3.0 → 3.1".
    fromTo: (from: string, to: string) => `${from} → ${to}`,
    // What each schema of `day.toml` added, in plain words, under the schema that brought it; a
    // migration lists those above the oldest date's schema.
    changes: {
      "3.1": ["Added the shop names of each input PDF"],
    } as Record<string, readonly string[]>,
    migrate: "Migrate",
    readOnly: "Open read-only",
    // Shown while the dates are written: `Migrating dates: 12 of 300`.
    progress: (done: number, all: number) => `Migrating dates: ${done} of ${all}`,
  },
  title: "The data folder cannot be opened",
  explain: "It can be opened read-only: everything can be looked at, and nothing is written.",
  readOnly: "Open read-only",
  // The title bar's mark and the Day screen's line in read-only mode.
  pill: "Read-only",
  dayLine: "Read-only: this copy changes nothing in the data folder.",
};
