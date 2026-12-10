// The Check data page's state (check-data.md): the dates, what **Check** found on each and on the
// sort rules, and **Fix**, asked first, in the shell's dialog. Read-only mode checks but fixes
// nothing. The markup is `CheckDataScreen.svelte`.

import {
  checkDate,
  rulesWithoutLabelOrder,
  writeLabelOrders,
  writeRuleOrders,
  type DateCheck,
  type Difference,
} from "./api/check";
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

// The batches of a result saved with no label order.
export const noOrderOf = (result: Result | undefined): number[] =>
  result && "no_label_order" in result ? result.no_label_order : [];

// Whether **Fix** has something to do on the date: orders that differ, or a missing label order.
export const toFix = (result: Result | undefined) =>
  differencesOf(result).length > 0 || noOrderOf(result).length > 0;

// The orders a result names, each once.
export const ordersOf = (result: Result | undefined) =>
  new Set(differencesOf(result).map((difference) => difference.order_id)).size;

// What the check found, without the label order.
function foundLine(result: DateCheck): string | null {
  const words = texts.check;
  switch (result.kind) {
    case "read":
      if (result.differences.length > 0) return words.differ(ordersOf(result));
      return result.no_label_order.length > 0 ? null : words.matches;
    case "no_batch":
      return words.noBatch;
    case "archived":
      return words.archived;
    case "changed":
      return words.changed;
    case "input_missing":
      return words.inputMissing(result.file);
    case "not_read":
      return result.why;
  }
}

// A date's line in the Result column, empty until it is checked: "2 orders differ, no label order ▸".
export function resultLine(result: Result | undefined): string {
  const words = texts.check;
  if (result === undefined) return "";
  if (result.kind === "checking") return result.line;
  if (result.kind === "error") return result.message;
  const parts = [foundLine(result), noOrderOf(result).length > 0 ? words.noLabelOrder : null];
  // A reason not read is a sentence of its own.
  const line = parts.filter((part) => part !== null).join(result.kind === "not_read" ? "; " : ", ");
  return line.charAt(0).toUpperCase() + line.slice(1) + (toFix(result) ? words.unfolds : "");
}

export class CheckDataPage {
  // Newest first; `null` until read.
  dates = $state<string[] | null>(null);
  results = $state<Record<string, Result>>({});
  // While **Check** goes through the dates.
  progress = $state<{ done: number; all: number } | null>(null);
  // While **Fix** goes through its dates, a fixed date checked again between them.
  fixing = $state(false);
  error = $state<string | null>(null);
  // The sort rules with no label order; null until checked.
  rules = $state<string[] | null>(null);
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

  // **Check**: the sort rules, then every date, newest first, one at a time; **Stop** ends it after
  // the date being read.
  check = async () => {
    if (this.busy()) return;
    const dates = this.dates ?? [];
    this.stopping = false;
    this.results = {};
    this.progress = { done: 0, all: dates.length };
    try {
      this.rules = await rulesWithoutLabelOrder();
    } catch (e) {
      this.error = String(e);
    }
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

  // While a check or a fix runs, neither starts again.
  busy = () => this.progress !== null || this.fixing;

  // The dates **Fix** has something to do on.
  toFix = () => (this.dates ?? []).filter((date) => toFix(this.results[date]));

  // **Fix** of a date or of the sort rules, or **Fix all**, asked first: the rules' legacy order
  // written in; each date's labels read again when its orders differ, the legacy order written
  // into its batches with none, then the date checked again. The open date is read again after.
  fix = async (dates: string[], rules = false) => {
    const ruleCount = rules ? (this.rules?.length ?? 0) : 0;
    if (access.readOnly || this.busy() || dates.length + ruleCount === 0) return;
    const day = dates.length > 0 ? formatShortDay(dates[0]) : "";
    if (!(await confirmBox.ask(texts.check.askFix(dates.length, ruleCount, day)))) return;
    this.fixing = true;
    try {
      await this.fixAll(dates, ruleCount > 0);
    } finally {
      this.fixing = false;
    }
    await Promise.all([this.shell.refreshOverview(), this.shell.refreshPanel()]);
  };

  private fixAll = async (dates: string[], rules: boolean) => {
    // A command that answers nothing gives null, as a failed wait does: `true` tells them apart.
    const done = (job: () => Promise<unknown>) => () => job().then(() => true);
    if (rules) {
      if ((await this.shell.waitFor(texts.check.fixingRules, done(writeRuleOrders))) === null) return;
      this.rules = await rulesWithoutLabelOrder();
    }
    for (const [at, date] of dates.entries()) {
      const line = texts.check.fixing(formatShortDay(date), at + 1, dates.length);
      const result = this.results[date];
      if (differencesOf(result).length > 0) {
        const read = await this.shell.waitFor(line, () => readLabelsAgain(date));
        if (read === null) break;
        if (!read.written) {
          this.results[date] = { kind: "error", message: texts.day.readAgainFailed(read.errors) };
          continue;
        }
      }
      if (noOrderOf(result).length > 0) {
        if ((await this.shell.waitFor(line, done(() => writeLabelOrders(date)))) === null) break;
      }
      this.fixed = [...this.fixed, date];
      await this.checkOne(date);
    }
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
