// The words of the start when the data folder cannot be opened as usual, and of read-only mode
// (start.md, *Read-only*).

import { isTampered, type UnfinishedChange } from "./lib/api/start";
import type { Question } from "./lib/confirm.svelte";
import { formatDay } from "./dates";

// A change's date on one line, by no-break spaces.
const dayOf = (change: UnfinishedChange) => formatDay(change.date).replaceAll(" ", "\u00a0");

// What a change that did not finish was doing: "Saving batch 5 of Mon, 23 Nov 2026".
export function doing(change: UnfinishedChange): string {
  const day = dayOf(change);
  switch (change.operation) {
    case "save":
      return `Saving batch ${change.batch} of ${day}`;
    case "amend":
      return `Amending batch ${change.batch} of ${day}`;
    case "undo":
      return `Reverting batch ${change.batch} of ${day}`;
    case "make_again":
      return `Creating ${change.file ?? "a PDF"} of ${day}`;
    // Which of the two marks is not known.
    case "mark":
      return `Marking a PDF of ${day} as done or sent`;
    case "fix":
      return `Fixing the data of ${day}`;
    case "migrate":
      return `Migrating the data of ${day}`;
    default:
      return `Changing the data of ${day}`;
  }
}

// What **View** opens: the batch, Check data, or the date. A migration has no screen of its own: it is
// asked about over the card. `guide` is what the card's line says to do.
function viewed(change: UnfinishedChange): { button: string; guide: string } {
  if (isTampered(change) || change.operation === "fix")
    return { button: "Check Data", guide: "Open Check data to complete the operation." };
  if (change.operation === "migrate") return { button: "Continue", guide: "Continue to complete the operation." };
  return change.batch === null
    ? { button: "View Date", guide: "View the date to check and complete the operation." }
    : { button: "View Batch", guide: "View batch to check and complete the operation." };
}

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
      if (rules === null) return count === 1 ? "1 date is in an older format" : "Some dates are in an older format";
      return count === 0 ? `${rules} are in an older format` : "Some files are in an older format";
    },
    why: (count: number, rules: string | null = null) => {
      const dates = count === 1 ? "1 date" : `${count} dates`;
      // "The parse rules, the sort rules and 2 dates": one *and*, before the last.
      const what = rules === null ? dates : count === 0 ? rules : `${rules.replace(" and ", ", ")} and ${dates}`;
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
      "Each courier's logos, tracking ID and keywords become a label profile named Default",
      `The old parser.toml is kept as ${backup}`,
    ],
    // `from` is the older file's schema: only 1.0 held the setting.
    configChanges: (backup: string, from: string) => [
      "The sort rules are written in a new format. Orders still go to the same groups.",
      ...(from === "1.0" ? ["The Delete output PDFs setting moves to app.toml"] : []),
      `The old config.toml is kept as ${backup}`,
    ],
    details: "Details",
    whatChanges: "What changes",
    dates: "Dates",
    // A date's `day.toml` from the schema it names to the one this version writes: "3.0 → 3.1".
    fromTo: (from: string, to: string) => `${from} → ${to}`,
    // What each schema of `day.toml` brings, in plain words, under the schema that brought it; a
    // migration lists those above the oldest date's schema.
    changes: {
      "3.1": ["The shop names of each input PDF are added"],
      "3.2": ["The pages each batch left out are added"],
      "4.0": [
        "Each date is saved as six files; all values are kept",
        "The input PDFs are read again to add details older versions did not save",
      ],
      "4.1": [
        "In each date, the sort rules are written in the new format too, and pages.csv is renamed to label-pages.csv",
      ],
    } as Record<string, readonly string[]>,
    migrate: "Migrate",
    readOnly: "Open in Read-only",
    // Shown while the dates are written: `Migrating dates: 12 of 300`.
    progress: (done: number, all: number) => `Migrating dates: ${done} of ${all}`,
  },
  unfinished: {
    title: "An unexpected error occurred",
    // "Saving batch 5 of Mon, 23 Nov 2026 was interrupted. View batch to check and complete the operation."
    interrupted: (change: UnfinishedChange) =>
      `${doing(change)} was interrupted. ${viewed(change).guide}`,
    nothingChanged: (change: UnfinishedChange) =>
      change.operation === "save"
        ? `Batch ${change.batch} of ${dayOf(change)} was not saved. No changes were made. Please save the batch again.`
        : `${doing(change)} was interrupted. No changes were made. Please try again.`,
    // What Packing cannot cause itself, on the card and in the bar.
    tampered: "Data was changed outside the app or damaged",
    toCheck: (change: UnfinishedChange) => `Check data of ${dayOf(change)} to find the problem.`,
    // In the bar of every screen while the change waits; the card's sentence is on hover.
    waitingShort: (change: UnfinishedChange) =>
      isTampered(change)
        ? startTexts.unfinished.tampered
        : `${doing(change).replace(` of ${dayOf(change)}`, "")} was interrupted`,
    // Asked on the operation's own screen.
    askAgain: (change: UnfinishedChange): Question => ({
      title: `${doing(change)} was interrupted`,
      body: "Try again?",
      ok: "Yes",
      cancel: "No",
    }),
    running: "Finishing the operation",
    // The green line on the date, once it is done.
    done: (change: UnfinishedChange) =>
      change.operation === "save" || change.operation === "amend"
        ? `Batch ${change.batch} was saved.`
        : "The operation was completed.",
    // The PDFs made again did not pass the check: the operation was cancelled.
    notPassed: (found: string[]) => `The output PDFs did not pass the check. No changes were made. ${found.join(" ")}`,
    // The box on Check data: what happened, and why it cannot be tried again.
    askDiscard: (change: UnfinishedChange) => {
      const why = !change.can_discard
        ? "both the operation data and the backup are corrupted"
        : change.state === "date_changed"
          ? "data was changed outside the app"
          : "the operation data is incomplete or corrupted";
      return `${doing(change)} was interrupted, and ${why}.`;
    },
    // What **Discard** loses.
    discardLine: (change: UnfinishedChange) => {
      if (change.operation === "save") return `Discard will cancel this operation. Batch ${change.batch} will not be saved.`;
      if (change.operation === "amend") return `Discard will cancel this operation. Changes to batch ${change.batch} will be lost.`;
      return "Discard will cancel this operation.";
    },
    noDiscard: "The data can no longer be fixed automatically. A technical fix is needed.",
    // After a resume that made PDFs it could not prove whole: the date shows them missing.
    leftOut: (count: number) =>
      count === 1
        ? "1 PDF could not be checked and was left out. It will be created again when you open or print it."
        : `${count} PDFs could not be checked and were left out. They will be created again when you open or print them.`,
    readOnly: "Open in Read-only",
    view: (change: UnfinishedChange) => viewed(change).button,
    ok: "OK",
    check: "Check Data",
    discard: "Discard",
  },
  title: "The data folder cannot be opened",
  explain: "Open in Read-only to view the data without changing it.",
  readOnly: "Open in Read-only",
  // The title bar's mark and the Day screen's line in read-only mode.
  pill: "Read-only",
  dayLine: "Read-only: the data can be viewed but not changed.",
};
