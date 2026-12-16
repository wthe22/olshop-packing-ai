// The words of the start when the data folder cannot be opened as usual, and of read-only mode
// (start.md, *Read-only*).

export const startTexts = {
  // The dates saved by an older schema of the same major number, and parse rules of an older format,
  // asked about before any date opens: a line why and a general note, the plain changes, the parse rules
  // and the dates behind *Details*. `count` is the dates; `rules` whether the parse rules are asked
  // about too.
  migration: {
    title: (count: number, rules: boolean) => {
      if (!rules) return "Some dates are in an older format";
      return count === 0 ? "The parse rules are in an older format" : "Some files are in an older format";
    },
    why: (count: number, rules = false) => {
      const dates = count === 1 ? "1 date" : `${count} dates`;
      const what = rules ? (count === 0 ? "The parse rules" : `The parse rules and ${dates}`) : dates;
      const them = rules || count !== 1 ? "them" : "it";
      return `${what} ${rules || count !== 1 ? "were" : "was"} saved by an older version. Migrate ${them} to make ${them} compatible with this version.`;
    },
    note: (count: number, rules = false) =>
      `Note: after migrating, older versions of Packing may not be able to open or change ${count === 1 && !rules ? "it" : "them"}.`,
    // After a migration that left something: the parse rules, the dates or both.
    left: (count: number, rules = false) => {
      const dates =
        count === 1
          ? "1 date could not be migrated and stays as it is."
          : `${count} dates could not be migrated and stay as they are.`;
      if (!rules) return dates;
      const own = "The parse rules could not be migrated and stay as they are.";
      return count === 0 ? own : `${own} ${dates}`;
    },
    // The parse rules' part of *Details*: what migrating them changes, and their row.
    rules: "Parse rules",
    rulesFile: "parser.toml",
    rulesChanges: (backup: string) => [
      "Each courier's logos, tracking ID and words become a label profile named Default",
      `The old file is kept as ${backup}`,
    ],
    details: "Details",
    whatChanges: "What changes",
    dates: "Dates",
    // A date's `day.toml` from the schema it names to the one this version writes: "3.0 → 3.1".
    fromTo: (from: string, to: string) => `${from} → ${to}`,
    // What each schema of `day.toml` added, in plain words, under the schema that brought it; a
    // migration lists those above the oldest date's schema.
    changes: {
      "3.1": ["Added the shop names of each input PDF"],
      "3.2": ["Added the pages each batch left out"],
    } as Record<string, readonly string[]>,
    migrate: "Migrate",
    readOnly: "Open read-only",
    // Shown while the dates are written: `Migrating dates: 12 of 300`.
    progress: (done: number, all: number) => `Migrating dates: ${done} of ${all}`,
  },
  unfinished: {
    // The card's title: "Saving batch 5 of Mon, 23 Nov 2026 did not finish".
    title: (what: string) => `${what} did not finish`,
    // What the change was doing, by the operation `operation.toml` names.
    what: (operation: string | null, day: string, batch: number | null, file: string | null) => {
      switch (operation) {
        case "save":
          return `Saving batch ${batch} of ${day}`;
        case "amend":
          return `Amending batch ${batch} of ${day}`;
        case "undo":
          return `Undoing batch ${batch} of ${day}`;
        case "reprint":
          return `Making ${file ?? "a reprint"} on ${day}`;
        case "make_again":
          return `Making ${file ?? "a PDF"} of ${day} again`;
        case "mark":
          return `A mark on ${day}`;
        case "read_again":
          return `Reading the labels of ${day} again`;
        case "fix":
          return `Fixing ${day}`;
        case "migrate":
          return `Migrating ${day}`;
        default:
          return `A change of ${day}`;
      }
    },
    before: "Packing stopped before it finished. The date is as it was before.",
    after: "Packing stopped while moving its files. Discard puts the date back as it was before.",
    cannotResume: (why: string) => `It cannot be resumed: ${why}.`,
    cannotDiscard: (why: string) => `It cannot be discarded: ${why}.`,
    // Neither is possible: the date waits, and the card can only be passed.
    neither: "The date cannot be changed until this is fixed.",
    findings: "The check found problems. Nothing is saved yet.",
    errors: "Errors",
    warnings: "Warnings",
    // After a resume that made PDFs it could not prove whole: the date shows them missing.
    leftOut: (count: number) =>
      count === 1
        ? "1 PDF could not be checked and was left out. Make it again from the date."
        : `${count} PDFs could not be checked and were left out. Make them again from the date.`,
    details: "Details",
    folder: "Folder",
    steps: "Steps done",
    resume: "Resume",
    discard: "Discard",
    saveAnyway: "Save anyway",
    skip: "Skip",
    // More changes wait after this one.
    more: (count: number) => (count === 1 ? "1 more change did not finish." : `${count} more changes did not finish.`),
  },
  title: "The data folder cannot be opened",
  explain: "It can be opened read-only: everything can be looked at, and nothing is written.",
  readOnly: "Open read-only",
  // The title bar's mark and the Day screen's line in read-only mode.
  pill: "Read-only",
  dayLine: "Read-only: this copy changes nothing in the data folder.",
};
