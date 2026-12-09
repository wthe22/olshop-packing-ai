// The words of the start when the data folder cannot be opened as usual, and of read-only mode
// (start.md, *Read-only*).

export const startTexts = {
  // The dates saved by an older schema of the same major number, asked about before any date opens:
  // the version that saved them still opens them afterwards, for viewing only.
  migration: {
    title: "Some dates are in an older format",
    why: (count: number) =>
      `${count === 1 ? "1 date was" : `${count} dates were`} saved by an older version. Migrating writes ${count === 1 ? "its day.toml" : "their day.toml files"} again; nothing else changes. Afterwards that version opens ${count === 1 ? "it" : "them"} for viewing only.`,
    readOnlyHint: "Open read-only to look at them without changing anything.",
    left: (count: number) =>
      `${count === 1 ? "1 date" : `${count} dates`} could not be migrated and stays as it is.`,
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
