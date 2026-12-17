// The Check data page's state (check-data.md): the dates, what **Check** found on each and on the
// sort rules, and **Fix**, asked first, in the shell's dialog. Read-only mode checks but fixes
// nothing. The markup is `CheckDataScreen.svelte`.

import {
  answerCheckLogo,
  checkDate,
  migrateDay,
  rulesWithoutLabelOrder,
  writeLabelOrders,
  writeRuleOrders,
  type DateCheck,
  type Difference,
  type PageRead,
  type Problem,
  type Unknown,
} from "./api/check";
import { cancelRead, type LogoAnswer, type ProfileOn } from "./api/batch";
import { addCourier, type NewCourier } from "./api/couriers";
import { newCourierProfile, parseRules, profilesOn } from "./api/parseRules";
import type { Asked } from "./logoPrompt";
import { onReadAgainStep, readLabelsAgain, type ReadAgainStep } from "./api/day";
import { panelDates } from "./api/panel";
import { confirmBox } from "./confirm.svelte";
import { access } from "./readOnly.svelte";
import type { Shell } from "./shell.svelte";
import { formatShortDay } from "../dates";
import { texts } from "../texts";

// A date's result: being checked (its line), what the check found, or what stopped it. `named`: how
// many of its logos **Name** answered since it was checked, which a check of it would read anew.
export type Result =
  | { kind: "checking"; line: string }
  | (DateCheck & { named?: number })
  | { kind: "error"; message: string };

// How many of a result's logos were named since it was checked.
export const namedOf = (result: Result | undefined): number => (result && "named" in result ? (result.named ?? 0) : 0);

export const differencesOf = (result: Result | undefined): Difference[] =>
  result?.kind === "read" ? result.differences : [];

// The pages of a result that read otherwise than they were saved.
export const pagesOf = (result: Result | undefined): PageRead[] =>
  result?.kind === "read" && "pages" in result ? result.pages : [];

// The batches of a result saved with no label order.
export const noOrderOf = (result: Result | undefined): number[] =>
  result && "no_label_order" in result ? result.no_label_order : [];

// The logos of a result the rules do not know.
export const unknownOf = (result: Result | undefined): Unknown[] =>
  result?.kind === "read" ? result.unknown : [];

// What the logo prompt shows of one, as reading labels asks it.
export const asked = (unknown: Unknown): Asked => ({
  hash: unknown.key,
  pages: unknown.pages,
  orders: unknown.orders,
  picture: unknown.picture,
  page: unknown.page,
  tracking_id: unknown.tracking_id,
});

// The saved values of a result that do not make sense, and the older format it is in.
export const problemsOf = (result: Result | undefined): Problem[] =>
  result && "problems" in result ? result.problems : [];
export const oldFormatOf = (result: Result | undefined): string | null =>
  result && "old_format" in result ? result.old_format : null;

// Whether the date unfolds: something to fix, a logo to name, a page or a value to look at.
export const unfolds = (result: Result | undefined) =>
  toFix(result) || unknownOf(result).length > 0 || pagesOf(result).length > 0 || problemsOf(result).length > 0;

// Whether **Fix** has something to do on the date: orders that differ, a missing label order, or
// an older format.
export const toFix = (result: Result | undefined) =>
  differencesOf(result).length > 0 || noOrderOf(result).length > 0 || oldFormatOf(result) !== null;

// The orders a result names, each once.
export const ordersOf = (result: Result | undefined) =>
  new Set(differencesOf(result).map((difference) => difference.order_id)).size;

// What the check found, without the label order. A logo named since says nothing matches yet.
function foundLine(result: DateCheck & { named?: number }): string | null {
  const words = texts.check;
  switch (result.kind) {
    case "read":
      if (result.differences.length > 0) return words.differ(ordersOf(result));
      return toFix(result) || unfolds(result) || namedOf(result) > 0 ? null : words.matches;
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
    case "stopped":
      return words.stopped;
  }
}

// A date's line in the Result column, empty until it is checked: "2 orders differ, no label order ▸".
export function resultLine(result: Result | undefined): string {
  const words = texts.check;
  if (result === undefined) return "";
  if (result.kind === "checking") return result.line;
  if (result.kind === "error") return result.message;
  const logos = unknownOf(result).length;
  const parts = [
    foundLine(result),
    logos > 0 ? words.toName(logos) : null,
    namedOf(result) > 0 ? words.named(namedOf(result)) : null,
    pagesOf(result).length > 0 ? words.pagesRead(pagesOf(result).length) : null,
    problemsOf(result).length > 0 ? words.problems(problemsOf(result).length) : null,
    oldFormatOf(result) !== null ? words.olderFormat : null,
    noOrderOf(result).length > 0 ? words.noLabelOrder : null,
  ];
  // A reason not read is a sentence of its own.
  const line = parts.filter((part) => part !== null).join(result.kind === "not_read" ? "; " : ", ");
  return line.charAt(0).toUpperCase() + line.slice(1) + (unfolds(result) ? words.unfolds : "");
}

export class CheckDataPage {
  // Newest first; `null` until read.
  dates = $state<string[] | null>(null);
  results = $state<Record<string, Result>>({});
  // While **Check** goes through the dates.
  // `day`: the one date a row's **Check** reads; null for more.
  progress = $state<{ done: number; all: number; day: string | null } | null>(null);
  // How far the date being read is, for a one-date check's bar.
  reading = $state<ReadAgainStep | null>(null);
  // While **Fix** goes through its dates, a fixed date checked again between them.
  fixing = $state(false);
  error = $state<string | null>(null);
  // The sort rules with no label order; null until checked.
  rules = $state<string[] | null>(null);
  // **Name**: the logo asked about now, the date's others after it, and the names of the label
  // profiles that are on.
  naming = $state<{ date: string; asking: Unknown; left: Unknown[] } | null>(null);
  profiles = $state<ProfileOn[]>([]);
  // The couriers' IDs, which a *New courier* cannot be given.
  codes = $state<string[]>([]);
  // The logos answered in this round of **Name**.
  private named: string[] = [];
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

  // The dates **Check all** has still to read: never checked, stopped, or with a logo named since.
  left = () => (this.dates ?? []).filter((date) => {
    const result = this.results[date];
    return result === undefined || result.kind === "stopped" || namedOf(result) > 0;
  });

  // **Check all**: the sort rules, then every date, newest first, one at a time; **Stop** ends it
  // after the date being read. After a stop it carries on with the dates left, keeping what the
  // others gave; with none left it starts again from the top.
  check = async () => {
    if (this.busy()) return;
    const all = this.dates ?? [];
    let dates = this.left();
    if (dates.length === 0 || this.rules === null) {
      if (dates.length === 0) {
        this.results = {};
        dates = all;
      }
      try {
        this.rules = await rulesWithoutLabelOrder();
      } catch (e) {
        this.error = String(e);
      }
    }
    await this.checkDates(dates, all.length - dates.length);
  };

  // **Check** on one date's row: that date alone; the others keep what they gave.
  checkDay = async (date: string) => {
    if (this.busy()) return;
    await this.checkDates([date]);
  };

  // `dates` checked one at a time, with the progress line and **Stop**; `before` dates of the round
  // were checked already, so the line counts on from them.
  private checkDates = async (dates: string[], before = 0) => {
    this.stopping = false;
    const day = dates.length === 1 && before === 0 ? dates[0] : null;
    const all = before + dates.length;
    this.progress = { done: before, all, day };
    try {
      for (const [at, date] of dates.entries()) {
        if (this.stopping) break;
        await this.checkOne(date);
        this.progress = { done: before + at + 1, all, day };
      }
    } finally {
      this.progress = null;
    }
  };

  // **Stop**: the date being read ends at its next page, and no other starts.
  stop = () => {
    this.stopping = true;
    cancelRead().catch((e) => (this.error = String(e)));
  };

  // While a check or a fix runs, neither starts again.
  busy = () => this.progress !== null || this.fixing || this.naming !== null;

  // **Name** on a date: each logo of it asked about in turn, as reading labels asks.
  name = async (date: string) => {
    const [first, ...left] = unknownOf(this.results[date]);
    if (access.readOnly || this.busy() || first === undefined) return;
    try {
      const rules = await parseRules();
      this.profiles = profilesOn(rules);
      this.codes = rules.couriers.map((courier) => courier.code);
    } catch (e) {
      this.error = String(e);
      return;
    }
    this.named = [];
    this.naming = { date, asking: first, left };
  };

  // The answer about the one asked: written, then the next. After the last, or *Skip all* (`answer`
  // null), nothing is checked: every date carrying a logo answered says so, its result otherwise as
  // it was, until the owner checks it.
  answer = async (answer: LogoAnswer | null) => {
    const naming = this.naming;
    if (naming === null) return;
    const { asking, left } = naming;
    if (answer !== null) {
      try {
        await answerCheckLogo(asking.key, answer);
        if (answer.kind !== "skip") this.named.push(asking.key);
      } catch (e) {
        this.error = String(e);
      }
    }
    const [next, ...rest] = answer === null ? [] : left;
    if (next !== undefined) {
      this.naming = { ...naming, asking: next, left: rest };
      return;
    }
    this.naming = null;
    for (const date of this.dates ?? []) {
      const result = this.results[date];
      if (result?.kind !== "read") continue;
      const named = result.unknown.filter((unknown) => this.named.includes(unknown.key)).length;
      if (named === 0) continue;
      const unknown = result.unknown.filter((one) => !this.named.includes(one.key));
      this.results[date] = { ...result, unknown, named: namedOf(result) + named };
    }
  };

  // *New courier*: written into `parser.toml`, then the answer naming it; the error, or null.
  newCourier = async (edit: NewCourier): Promise<string | null> => {
    let made;
    try {
      const rules = await addCourier(edit);
      this.profiles = profilesOn(rules);
      this.codes = rules.couriers.map((courier) => courier.code);
      made = newCourierProfile(rules, edit.code);
    } catch (e) {
      return String(e);
    }
    await this.answer({ kind: "profile", ...made });
    return null;
  };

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
      if (oldFormatOf(result) !== null && differencesOf(result).length === 0) {
        if ((await this.shell.waitFor(line, done(() => migrateDay(date)))) === null) break;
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
    this.reading = null;
    // A step that comes after the result is late: the result stays.
    const stop = await onReadAgainStep((step) => {
      if (this.results[date]?.kind !== "checking") return;
      this.reading = step;
      const where = texts.check.reading(step.pdf, step.pdfs, step.page, step.pages);
      this.results[date] = { kind: "checking", line: texts.check.checkingPage(where) };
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
