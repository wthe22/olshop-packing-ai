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
      return `Creating ${change.file ?? "a PDF"} of ${day} again`;
    case "mark":
      return `Marking a PDF of ${day}`;
    case "fix":
      return `Fixing ${day}`;
    case "migrate":
      return `Migrating ${day}`;
    default:
      return `Changing ${day}`;
  }
}

// What **View** opens: the batch, Check data, or the date. A migration has no screen of its own.
function viewed(change: UnfinishedChange): { button: string; guide: string } {
  if (isTampered(change) || change.operation === "fix") return { button: "Check Data", guide: "Check data" };
  if (change.operation === "migrate") return { button: "View", guide: "View the date" };
  return change.batch === null
    ? { button: "View Date", guide: "View the date" }
    : { button: "View Batch", guide: "View batch" };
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
    title: "An unexpected error occurred",
    // "Saving batch 5 of Mon, 23 Nov 2026 was interrupted. View batch to check and complete the operation."
    interrupted: (change: UnfinishedChange) =>
      `${doing(change)} was interrupted. ${viewed(change).guide} to check and complete the operation.`,
    nothingChanged: (change: UnfinishedChange) =>
      change.operation === "save"
        ? `Batch ${change.batch} of ${dayOf(change)} was not saved. No changes were made. Please save the batch again.`
        : `${doing(change)} was interrupted. No changes were made. Please try again.`,
    // What Packing cannot cause itself.
    tampered: "Data tampering or disk corruption was detected",
    toCheck: (change: UnfinishedChange) => `Check data of ${dayOf(change)} to find the problem.`,
    // In the bar of every screen while the change waits; the card's sentence is on hover.
    waitingShort: (change: UnfinishedChange) =>
      isTampered(change)
        ? "Data tampering or disk corruption"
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
          ? "data of this date was changed outside Packing"
          : "the operation data is incomplete or corrupted";
      return `${doing(change)} was interrupted, and ${why}.`;
    },
    // What **Discard** loses.
    discardLine: (change: UnfinishedChange) => {
      if (change.operation === "save") return `Discard will cancel this operation. Batch ${change.batch} will not be saved.`;
      if (change.operation === "amend") return `Discard will cancel this operation. Changes to batch ${change.batch} will be lost.`;
      return "Discard will cancel this operation.";
    },
    noDiscard: "This date can no longer be fixed automatically. A technical fix is needed.",
    // After a resume that made PDFs it could not prove whole: the date shows them missing.
    leftOut: (count: number) =>
      count === 1
        ? "1 PDF could not be checked and was left out. Make it again from the date."
        : `${count} PDFs could not be checked and were left out. Make them again from the date.`,
    readOnly: "Open in Read-only",
    view: (change: UnfinishedChange) => viewed(change).button,
    ok: "OK",
    check: "Check Data",
    discard: "Discard",
  },
  title: "The data folder cannot be opened",
  explain: "Open it as read-only to view the data without changing it.",
  readOnly: "Open in Read-only",
  // The title bar's mark and the Day screen's line in read-only mode.
  pill: "Read-only",
  dayLine: "Read-only: the data can be viewed but not changed.",
};
