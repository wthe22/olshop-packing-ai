// The words of the start when the data folder cannot be opened as usual, and of read-only mode
// (start.md, *Read-only*).

export const startTexts = {
  // The dates saved by an older schema of the same major number, and rules files of an older format,
  // asked about before any date opens: a line why and a general note, the plain changes, the rules
  // files and the dates behind *Details*. `count` is the dates; `rules` names the rules files asked
  // about too, "The parse rules", or is null.
  migration: {
    // The rules files of an older format in words, null for none.
    rulesNamed: (parser: boolean, config: boolean) => {
      const named = [...(parser ? ["the parse rules"] : []), ...(config ? ["the sort rules"] : [])];
      if (named.length === 0) return null;
      const said = named.join(" and ");
      return said[0].toUpperCase() + said.slice(1);
    },
    title: (count: number, rules: string | null) => {
      if (rules === null) return "Some dates are in an older format";
      return count === 0 ? `${rules} are in an older format` : "Some files are in an older format";
    },
    why: (count: number, rules: string | null = null) => {
      const dates = count === 1 ? "1 date" : `${count} dates`;
      const what = rules === null ? dates : count === 0 ? rules : `${rules} and ${dates}`;
      const one = rules === null && count === 1;
      const them = one ? "it" : "them";
      return `${what} ${one ? "was" : "were"} saved by an older version. Migrate ${them} to use ${them} in this version.`;
    },
    note: (count: number, rules: string | null = null) =>
      `Older versions may not be able to use ${count === 1 && rules === null ? "it" : "them"} afterwards.`,
    // After a migration that left something: the rules files, the dates or both.
    left: (count: number, rules: string | null = null) => {
      const dates =
        count === 1
          ? "1 date could not be migrated and stays as it is."
          : `${count} dates could not be migrated and stay as they are.`;
      if (rules === null) return dates;
      const own = `${rules} could not be migrated and stay as they are.`;
      return count === 0 ? own : `${own} ${dates}`;
    },
    // The rules files' part of *Details*: what migrating each changes, and their rows.
    rules: "Rules files",
    parserFile: "parser.toml",
    configFile: "config.toml",
    parserChanges: (backup: string) => [
      "Each courier's logos, tracking ID and words become a label profile named Default",
      `The old file is kept as ${backup}`,
    ],
    configChanges: (backup: string) => [
      "The sort rules are written in the new format: what they do stays the same",
      "What Delete output PDFs is set to moves to app.toml",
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
      "4.0": [
        "Each date is written as six files; every value saved or typed stays",
        "The stored input PDFs are read once, for what older versions did not keep",
      ],
    } as Record<string, readonly string[]>,
    migrate: "Migrate",
    readOnly: "Open in Read-only",
    // Shown while the dates are written: `Migrating dates: 12 of 300`.
    progress: (done: number, all: number) => `Migrating dates: ${done} of ${all}`,
  },
  unfinished: {
    title: "Unsaved changes due to an error",
    // The line under it: "Unexpected error occurred while saving batch 5 of Mon, 23 Nov 2026."
    why: (what: string) => `Unexpected error occurred while ${what}.`,
    // What the change was doing, by the operation `operation.toml` names.
    what: (operation: string | null, day: string, batch: number | null, file: string | null) => {
      switch (operation) {
        case "save":
          return `saving batch ${batch} of ${day}`;
        case "amend":
          return `amending batch ${batch} of ${day}`;
        case "undo":
          return `reverting batch ${batch} of ${day}`;
        case "make_again":
          return `creating ${file ?? "a PDF"} of ${day} again`;
        case "mark":
          return `marking a PDF of ${day}`;
        case "fix":
          return `fixing ${day}`;
        case "migrate":
          return `migrating ${day}`;
        default:
          return `changing ${day}`;
      }
    },
    // Files may have been moved whatever step it stopped at.
    partly: "Data of this date may be incomplete or inconsistent.",
    // On top of every screen while the change waits, before **Resolve Error**.
    waiting: (days: string[]) => `Data of ${days.join(" and ")} may be incomplete or inconsistent due to an error.`,
    resolve: "Resolve Error",
    // What can be done, and what each button does. What Packing cannot cause itself is warned as tampering
    // or a failing disk.
    either: "Resume Operation will finish the operation. Discard will restore this date to its previous state.",
    nothingChanged: "Nothing was changed. After you discard the operation, it can safely be done again.",
    tampered: "Data tampering or disk corruption was detected.",
    operationDamaged:
      "The operation file is damaged, so the operation cannot be resumed. Discard will restore this date to its previous state.",
    dateChanged: "The files of this date were changed outside Packing, so the operation cannot be resumed.",
    checkAfter:
      "Discard and Check Data will discard the operation, keep the outside changes, and check this date for errors.",
    // The dialog of a resume whose PDFs did not pass the check.
    findings: (mayKeep: boolean) =>
      `${mayKeep ? "Save anyway will save the batch with these errors. " : ""}Discard will restore this date to its previous state.`,
    // The green line on the date, once answered.
    resumed: "The operation was completed.",
    discarded: "The operation was discarded.",
    onlyResume: "The backup of this date is damaged, so the operation cannot be undone. The only safe action is to resume.",
    onlyView:
      "The backup and the operation file are both damaged. The data can only be viewed. To make changes again, restore the data folder from a backup copy.",
    // After a resume that made PDFs it could not prove whole: the date shows them missing.
    leftOut: (count: number) =>
      count === 1
        ? "1 PDF could not be checked and was left out. Make it again from the date."
        : `${count} PDFs could not be checked and were left out. Make them again from the date.`,
    details: "Details",
    folder: "Folder",
    steps: "Steps done",
    readOnly: "Open in Read-only",
    resume: "Resume Operation",
    discard: "Discard",
    discardAndCheck: "Discard and Check Data",
  },
  title: "The data folder cannot be opened",
  explain: "Open it as read-only to view the data without changing it.",
  readOnly: "Open in Read-only",
  // The title bar's mark and the Day screen's line in read-only mode.
  pill: "Read-only",
  dayLine: "Read-only: the data can be viewed but not changed.",
};
