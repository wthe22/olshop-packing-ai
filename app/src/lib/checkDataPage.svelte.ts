// The Check data page's state (check-data.md): the dates, what **Check** found on each, and
// **Fix**, asked first, in the shell's dialog. Read-only mode checks but fixes nothing. The markup
// is `CheckDataScreen.svelte`.

import { checkDate, type DateCheck, type Difference } from "./api/check";
import { onReadAgainStep, readLabelsAgain } from "./api/day";
import { panelDates } from "./api/panel";
import { confirmBox } from "./confirm.svelte";
import { access } from "./readOnly.svelte";
import type { Shell } from "./shell.svelte";
import { formatShortDay } from "../dates";
import { texts } from "../texts";

// A date's result: being checked (its line), what the check found, or what stopped it.
export type Result = { kind: "checking"; line: string } | DateCheck | { kind: "error"; message: string };

export const differencesOf = (result: Result | undefined): Difference[] =>
  result?.kind === "read" ? result.differences : [];

// The orders a result names, each once.
export const ordersOf = (result: Result | undefined) =>
  new Set(differencesOf(result).map((difference) => difference.order_id)).size;

// A date's line in the Result column; empty until it is checked.
export function resultLine(result: Result | undefined): string {
  const words = texts.check;
  switch (result?.kind) {
    case undefined:
      return "";
    case "checking":
      return result.line;
    case "read":
      return result.differences.length === 0 ? words.matches : words.differ(ordersOf(result));
    case "no_batch":
      return words.noBatch;
    case "archived":
      return words.archived;
    case "changed":
      return words.changed;
    case "input_missing":
      return words.inputMissing(result.file);
    case "error":
      return result.message;
  }
}

export class CheckDataPage {
  // Newest first; `null` until read.
  dates = $state<string[] | null>(null);
  results = $state<Record<string, Result>>({});
  // While **Check** goes through the dates.
  progress = $state<{ done: number; all: number } | null>(null);
  error = $state<string | null>(null);
  // The dates fixed since the page opened.
  fixed = $state<string[]>([]);
  private stopping = false;

  private readonly shell: Shell;

  constructor(shell: Shell) {
    this.shell = shell;
  }

  load = async () => {
    try {
      const view = await panelDates([]);
      this.dates = view.dates.filter((row) => row.folder !== null).map((row) => row.date);
    } catch (e) {
      this.error = String(e);
    }
  };

  // **Check**: every date, newest first, one at a time; **Stop** ends it after the date being read.
  check = async () => {
    const dates = this.dates ?? [];
    this.stopping = false;
    this.results = {};
    this.progress = { done: 0, all: dates.length };
    for (const [at, date] of dates.entries()) {
      if (this.stopping) break;
      await this.checkOne(date);
      this.progress = { done: at + 1, all: dates.length };
    }
    this.progress = null;
  };

  stop = () => {
    this.stopping = true;
  };

  // The dates whose orders differ from their labels.
  differing = () => (this.dates ?? []).filter((date) => differencesOf(this.results[date]).length > 0);

  // The orders that differ on every date.
  ordersDiffering = () => this.differing().reduce((sum, date) => sum + ordersOf(this.results[date]), 0);

  // **Fix** of a date or **Fix all**, asked first: each date read again from its labels, then
  // checked again; the date shown is read again after.
  fix = async (dates: string[]) => {
    if (access.readOnly || this.progress !== null || dates.length === 0) return;
    if (!(await confirmBox.ask(texts.check.askFix(dates.length, formatShortDay(dates[0]))))) return;
    for (const [at, date] of dates.entries()) {
      const line = texts.check.fixing(formatShortDay(date), at + 1, dates.length);
      const result = await this.shell.waitFor(line, () => readLabelsAgain(date));
      if (result === null) break;
      if (!result.written) {
        this.results[date] = { kind: "error", message: texts.day.readAgainFailed(result.errors) };
        continue;
      }
      this.fixed = [...this.fixed, date];
      await this.checkOne(date);
    }
    await Promise.all([this.shell.refreshOverview(), this.shell.refreshPanel()]);
  };

  private checkOne = async (date: string) => {
    this.results[date] = { kind: "checking", line: texts.check.checking };
    // A step that comes after the result is late: the result stays.
    const stop = await onReadAgainStep((step) => {
      if (step.kind === "page" && this.results[date]?.kind === "checking") {
        this.results[date] = { kind: "checking", line: texts.check.checkingPage(step.page, step.pages) };
      }
    });
    try {
      this.results[date] = await checkDate(date);
    } catch (e) {
      this.results[date] = { kind: "error", message: String(e) };
    } finally {
      stop();
    }
  };
}
