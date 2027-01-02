// @vitest-environment jsdom

// The Check data page against the faked back end: **Check all** reads the sort rules, then every date
// newest first, and keeps what each gave; **Stop** ends the date being read, and **Check all** then
// carries on where it stopped; **Name** checks no date on its own; **Fix** asks
// first, writes the legacy order into the rules with none, fixes a date whose orders differ,
// migrates one of an older format, and checks it again; read-only, nothing is fixed. Then its
// words, and the page drawn: the sort rules and a date to fix unfold, and closing it stops a check.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { render, screen, fireEvent, waitFor, cleanup } from "@testing-library/svelte";

import { useBackend, emitEvent } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { answerQuestions } from "./answers.mjs";
import { profile } from "./fixtures.ts";
import { texts } from "../src/texts.ts";

const { CheckDataPage, resultLine } = await import("../src/lib/checkDataPage.svelte.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { default: CheckDataScreen } = await import("../src/lib/CheckDataScreen.svelte");

const ORDER = "580000000000000001";
const VARIANT = { batch: 1, order_id: ORDER, field: "variant", saved: "Chrome,Yamah a", label: "Chrome,Yamaha" };
const TRACKING = { batch: 1, order_id: ORDER, field: "tracking_id", saved: "JY0000001234", label: "JY0000001234A" };
// A courier logo the rules do not know, on 2026-09-30.
const LOGO = { key: "0123456789abcdef", pages: 2, orders: 2, picture: null, page: "data:image/png;base64,page" };
// A label profile of the rules, as the Parse rules page gets it.
const jntProfile = (name) => profile(name, "jnt");
const JNT = { code: "jnt", name: "J&T Express" };
// The logo prompt's button of J&T Express's profile.
const JNT_DEFAULT = { courier: "jnt", courier_name: "J&T Express", name: "Default" };

// A page left out before that reads as an order now, and a saved order whose page reads as a
// packing list now.
const NEW_ORDER = { batch: 1, file: "labels_1.pdf", page: 9, kind: "order", order_id: "580000000000000005", reads: null, with: null };
const NO_ORDER = { batch: 1, file: "labels_1.pdf", page: 3, kind: "no_order", order_id: ORDER, reads: "packing_list", with: null };

// A saved city with a stray space, on the archived date.
const SPACES = { batch: 1, order_id: ORDER, kind: "spaces", field: "city", value: "Kota Bandung " };

// What each saved date gives at first: one whose orders differ, one of an older format, its
// labels not read, one with an unknown logo.
const FOUND = {
  "2026-11-23": { kind: "read", differences: [VARIANT, TRACKING], unknown: [], problems: [], old_format: null },
  "2026-10-26": { kind: "read", differences: [], unknown: [], pages: [], problems: [], old_format: "3.2" },
  "2026-09-30": { kind: "read", differences: [], unknown: [LOGO], problems: [], old_format: null },
};
// The date of an older format once migrated: archived, with a warning.
const MIGRATED = { kind: "archived", problems: [SPACES], old_format: null };

// A shell whose back end lists four dates (one never saved), and checks each date as `FOUND` says; a date fixed matches its labels from then on, and one
// migrated is `MIGRATED`. `onCheck` hears each date as its check starts.
function checking(onCheck = () => {}) {
  const read = new Set();
  const named = new Set();
  const migrated = new Set();
  let cancelled = false;
  const calls = useBackend({
    ...backend(),
    panel_dates: () => ({
      dates: ["2026-11-24", ...Object.keys(FOUND)].map((date) => ({
        date,
        folder: date === "2026-11-24" ? null : `D:/data/${date}`,
      })),
    }),
    check_date: ({ day }) => {
      cancelled = false;
      onCheck(day);
      emitEvent("check-step", { pdf: 2, pdfs: 5, page: 3, pages: 24 });
      if (cancelled) return { kind: "stopped", unknown: [], problems: [], old_format: null };
      if (migrated.has(day)) return { ...MIGRATED };
      const found = { ...FOUND[day] };
      if (read.has(day)) found.differences = [];
      if (found.unknown) found.unknown = found.unknown.filter((unknown) => !named.has(unknown.key));
      return found;
    },
    cancel_check: () => {
      cancelled = true;
      return null;
    },
    rules_list: () => ({ rules: [], text: "", couriers: [{ code: "jnt", name: "J&T Express" }], draft_rule: null }),
    // The logo prompt offers the label profiles that are on.
    parse_rules: () => ({ couriers: [JNT], profiles: [jntProfile("Default"), { ...profile("Old"), enabled: false }] }),
    courier_add: ({ edit }) => ({
      couriers: [JNT, { code: edit.code, name: edit.name }],
      profiles: [jntProfile("Default"), { ...profile("Default"), courier_code: "jne" }],
    }),
    answer_check_logo: ({ hash, answer }) => {
      if (answer.kind !== "skip") named.add(hash);
      return null;
    },
    fix_date: ({ day }) => {
      read.add(day);
      return { written: true, errors: ["What failed after the Fix."] };
    },
    migrate_day: ({ day }) => {
      migrated.add(day);
      return [];
    },
  });
  const shell = new Shell();
  shell.day = "2026-11-23";
  shell.today = "2026-12-10";
  const commands = (name) =>
    calls.filter((call) => call.command === name).map((call) => call.args?.day ?? call.args?.hash);
  return { shell, commands };
}

test("check reads every saved date newest first, and keeps what each gave", async () => {
  const { shell, commands } = checking();
  const page = new CheckDataPage(shell);
  await page.load();
  assert.deepEqual(page.dates, ["2026-11-23", "2026-10-26", "2026-09-30"], "a date never saved is not listed");
  await page.check();
  assert.deepEqual(commands("check_date"), page.dates);
  assert.equal(page.progress, null);
  assert.deepEqual(page.toFix(), ["2026-11-23", "2026-10-26"]);
  assert.equal(resultLine(page.results["2026-11-23"]), "1 order differs", "two fields of one order");
  assert.equal(resultLine(page.results["2026-10-26"]), "Data in an older format");
  assert.equal(resultLine(page.results["2026-09-30"]), "1 unknown courier logo");
});

test("name asks about each logo the rules do not know and checks no date; read-only, nothing", async () => {
  const { shell, commands } = checking();
  const page = new CheckDataPage(shell);
  await page.load();
  await page.check();
  access.readOnly = true;
  await page.name("2026-09-30");
  access.readOnly = false;
  assert.equal(page.naming, null, "read-only names nothing");

  await page.name("2026-09-30");
  assert.equal(page.naming.asking.key, LOGO.key);
  assert.deepEqual(page.profiles, [JNT_DEFAULT], "a profile that is off is not offered");
  assert.equal(page.busy(), true, "check and fix wait for the answer");
  await page.answer({ kind: "profile", courier: "jnt", name: "Default" });
  assert.equal(page.naming, null);
  assert.deepEqual(commands("answer_check_logo"), [LOGO.key]);
  assert.equal(commands("check_date").filter((day) => day === "2026-09-30").length, 1, "not checked again");
  assert.equal(page.progress, null);
  assert.equal(resultLine(page.results["2026-09-30"]), "1 courier logo named: check again");
  await page.checkDay("2026-09-30");
  assert.equal(resultLine(page.results["2026-09-30"]), "No differences");
});

test("New courier while naming writes the courier, then names the logo with it", async () => {
  const { shell, commands } = checking();
  const page = new CheckDataPage(shell);
  await page.load();
  await page.check();
  await page.name("2026-09-30");
  assert.deepEqual(page.codes, ["jnt"], "the IDs a new courier cannot have");
  assert.equal(await page.newCourier({ code: "jne", name: "JNE", tracking_id: "TG\\d{10}" }), null);
  assert.deepEqual(page.codes, ["jnt", "jne"]);
  assert.deepEqual(page.profiles, [JNT_DEFAULT, { courier: "jne", courier_name: "JNE", name: "Default" }]);
  assert.deepEqual(commands("answer_check_logo"), [LOGO.key]);
  assert.equal(page.naming, null);
  assert.equal(resultLine(page.results["2026-09-30"]), "1 courier logo named: check again");
});

test("check on a date's row checks it alone, and the others keep what they gave", async () => {
  const { shell, commands } = checking();
  const page = new CheckDataPage(shell);
  await page.load();
  let during = null;
  const checked = page.checkDay("2026-10-26");
  during = { ...page.progress };
  await checked;
  assert.deepEqual(during, { done: 0, all: 1, day: "2026-10-26" }, "Checking Mon, 26 Oct");
  assert.deepEqual(commands("check_date"), ["2026-10-26"]);
  assert.equal(page.progress, null);
  await page.check();
  const before = page.results["2026-11-23"];
  await page.checkDay("2026-09-30");
  assert.equal(page.results["2026-11-23"], before);
  assert.equal(commands("check_date").filter((day) => day === "2026-09-30").length, 2);
});

test("after naming, no date is checked; Check all reads only the dates named since, counting on", async () => {
  let page;
  let during = null;
  const { shell, commands } = checking(() => (during = { ...page.progress }));
  page = new CheckDataPage(shell);
  await page.load();
  await page.check();
  const checks = commands("check_date").length;
  await page.name("2026-09-30");
  await page.answer({ kind: "profile", courier: "jnt", name: "Default" });
  assert.equal(commands("check_date").length, checks, "nothing checked on its own");
  assert.equal(page.busy(), false);
  const kept = page.results["2026-11-23"];
  await page.check();
  assert.deepEqual(commands("check_date").slice(checks), ["2026-09-30"]);
  assert.deepEqual(during, { done: 2, all: 3, day: null }, "Checking dates: 2 of 3");
  assert.equal(page.results["2026-11-23"], kept);
  assert.equal(resultLine(page.results["2026-09-30"]), "No differences");
});

test("Check all after Stop carries on where it stopped; with none left it starts again from the top", async () => {
  let page;
  let stopAt = "2026-10-26";
  const { shell, commands } = checking((day) => day === stopAt && page.stop());
  page = new CheckDataPage(shell);
  await page.load();
  await page.check();
  assert.deepEqual(commands("check_date"), ["2026-11-23", "2026-10-26"]);
  assert.equal(resultLine(page.results["2026-10-26"]), "Stopped: not checked");
  const kept = page.results["2026-11-23"];
  stopAt = null;
  await page.check();
  assert.deepEqual(commands("check_date").slice(2), ["2026-10-26", "2026-09-30"], "the stopped date, then on");
  assert.equal(page.results["2026-11-23"], kept, "what was checked stays");
  await page.check();
  assert.deepEqual(commands("check_date").slice(4), page.dates, "all were checked: a new round");
});

test("stop ends the date being read, which says so, and starts no other", async () => {
  let page;
  const { shell, commands } = checking(() => page.stop());
  page = new CheckDataPage(shell);
  await page.load();
  await page.check();
  assert.deepEqual(commands("check_date"), ["2026-11-23"]);
  assert.equal(commands("cancel_check").length, 1, "the read ends at its next page");
  assert.equal(resultLine(page.results["2026-11-23"]), "Stopped: not checked");
  assert.equal(page.results["2026-10-26"], undefined);
});

test("fix asks first, fixes where orders differ, migrates an older format; read-only, nothing", async () => {
  const { shell, commands } = checking();
  const page = new CheckDataPage(shell);
  await page.load();
  await page.check();

  const asked = answerQuestions(() => false);
  await page.fix(["2026-11-23"]);
  assert.deepEqual(
    asked.map((question) => question.title),
    ["Fix Mon, 23 Nov?"],
  );
  assert.deepEqual(commands("fix_date"), [], "nothing on Cancel");

  access.readOnly = true;
  await page.fix(page.toFix());
  access.readOnly = false;
  assert.equal(asked.length, 1, "read-only asks nothing");

  const yes = answerQuestions(() => true);
  await page.fix(page.toFix());
  assert.equal(yes[0].title, "Fix 2 dates?");
  assert.deepEqual(commands("fix_date"), ["2026-11-23"], "the date of an older format is not fixed");
  assert.deepEqual(commands("migrate_day"), ["2026-10-26"], "it is migrated");
  assert.equal(shell.error, "What failed after the Fix.", "the date is fixed all the same");
  assert.equal(resultLine(page.results["2026-11-23"]), "No differences");
  assert.equal(resultLine(page.results["2026-10-26"]), "All PDFs deleted, 1 warning", "only listed");
  assert.deepEqual(page.toFix(), []);
});

test("while fix runs, a check or another fix starts only after it", async () => {
  let page;
  const started = [];
  const { shell, commands } = checking(() => {
    if (page.fixing) started.push(page.check(), page.fix(["2026-09-30"]));
  });
  page = new CheckDataPage(shell);
  await page.load();
  await page.check();
  const checked = commands("check_date").length;
  const asked = answerQuestions(() => true);
  await page.fix(page.toFix(), true);
  await Promise.all(started);
  assert.ok(started.length > 0, "tried while the fixed dates were checked again");
  assert.equal(asked.length, 1, "the second fix asks nothing");
  assert.equal(commands("check_date").length, checked + 2, "only the two fixed dates checked again");
  assert.deepEqual(page.toFix(), []);
});

test("the words of a date's result, a difference, an older format and the foot", () => {
  const words = texts.check;
  const found = (kind, extra = {}) => ({ kind, unknown: [], problems: [], old_format: null, ...extra });
  for (const [said, want] of [
    [resultLine(undefined), ""],
    [resultLine({ kind: "checking", line: words.checkingPage(words.reading(2, 5, 3, 24)) }), "Checking, PDF 2 of 5, page 3 of 24"],
    [words.checkingDay("Mon, 23 Nov", null), "Checking Mon, 23 Nov"],
    [words.checkingDay("Mon, 23 Nov", words.reading(2, 5, 3, 24)), "Checking Mon, 23 Nov: PDF 2 of 5, page 3 of 24"],
    [resultLine(found("read", { differences: [] })), "No differences"],
    [resultLine(found("read", { differences: [], old_format: "3.2" })), "Data in an older format"],
    [resultLine(found("no_batch")), "No batch"],
    [resultLine(found("changed", { files: ["label-pages.csv"] })), "Changed outside the app: label-pages.csv. Open this date on the Day screen to see what is wrong."],
    [resultLine(found("input_missing", { file: "1 Input 01 2365f9d158e9.pdf" })), "Input PDF missing: 1 Input 01 2365f9d158e9.pdf"],
    [resultLine({ kind: "error", message: "the shop of order 1 is in no account" }), "the shop of order 1 is in no account"],
    [resultLine(found("not_read", { why: "batch 1 cannot be read again: a logo is not known" })), "batch 1 cannot be read again: a logo is not known"],
    [
      resultLine(found("not_read", { why: "labels_1.pdf has 18 pages.", problems: [SPACES] })),
      "labels_1.pdf has 18 pages. 1 warning",
    ],
    [words.difference(ORDER, "variant", "Chrome,Yamah a", "Chrome,Yamaha"), `${ORDER} · Variant: Chrome,Yamah a → Chrome,Yamaha`],
    [words.difference(ORDER, "weight", null, "450"), `${ORDER} · Weight: (empty) → 450 g`],
    [words.difference(ORDER, "order_id", ORDER, "580000000000000009"), `${ORDER} · Order ID: ${ORDER} → 580000000000000009`],
    [resultLine(found("read", { differences: [], pages: [NEW_ORDER] })), "1 page reads differently now"],
    [resultLine(found("read", { differences: [VARIANT], pages: [NEW_ORDER, NO_ORDER] })), "1 order differs, 2 pages read differently now"],
    [words.page(NEW_ORDER), "labels_1.pdf, page 9 · Now reads as order 580000000000000005, in no output PDF"],
    [words.page({ ...NEW_ORDER, with: ORDER }), `labels_1.pdf, page 9 · Now reads as order 580000000000000005, printed with order ${ORDER}`],
    [words.page(NO_ORDER), `${ORDER} · Its page now reads as a packing list`],
    [words.page({ ...NO_ORDER, reads: "not_a_label" }), `${ORDER} · Its page no longer reads as a label`],
    [words.page({ ...NO_ORDER, reads: "no_order_id" }), `${ORDER} · Its page now reads as a label with no Order ID`],
    [words.page({ ...NO_ORDER, reads: "other_order" }), `${ORDER} · Its page now reads as a page of another order`],
    [words.page({ ...NO_ORDER, reads: "part_of", with: "580000000000000002" }), `${ORDER} · Its page now reads as part of order 580000000000000002`],
    [words.page({ ...NO_ORDER, reads: "copy_of", with: "580000000000000002" }), `${ORDER} · Its page now reads as a left-out copy of order 580000000000000002`],
    [words.page({ ...NO_ORDER, reads: "nothing" }), `${ORDER} · Its page no longer reads as an order`],
    [resultLine(found("read", { differences: [VARIANT], unknown: [LOGO, LOGO] })), "1 order differs, 2 unknown courier logos"],
    [words.unknown(3), "Unknown courier logo · 3 orders keep their saved courier"],
    [words.unknown(1), "Unknown courier logo · 1 order keeps its saved courier"],
    [resultLine(found("archived", { problems: [SPACES, SPACES] })), "All PDFs deleted, 2 warnings"],
    [words.problem(ORDER, "spaces", "city", "Kota Bandung "), `${ORDER} · City: "Kota Bandung " has extra spaces`],
    [words.problem(ORDER, "unknown_courier", null, "zzz"), `${ORDER} · Courier zzz is not in the parse rules`],
    [words.problem(ORDER, "pages", null, "3-9"), `${ORDER} · Pages 3–9 are not in the input PDF`],
    [words.problem(ORDER, "pages", null, "9-9"), `${ORDER} · Page 9 is not in the input PDF`],
    [words.oldFormat("3.2"), "Saved in format 3.2. Fix updates it."],
    [words.fixFailed(["Page 3 is in no output PDF."]), "Not fixed, and nothing was changed. Page 3 is in no output PDF."],
    [words.foot(3), "3 dates to fix"],
    [words.foot(1), "1 date to fix"],
    [words.askFix(3, "Mon, 23 Nov").title, "Fix 3 dates?"],
    [words.askFix(1, "Mon, 23 Nov").title, "Fix Mon, 23 Nov?"],
    [words.checkingOf(12, 32), "Checking dates: 12 of 32"],
    [words.fixing("Mon, 23 Nov", 1, 3), "Fixing: Mon, 23 Nov, 1 of 3"],
  ]) {
    assert.equal(said, want);
  }
});

test("the page unfolds a date to fix, and fixes them all from its foot", async () => {
  const { shell, commands } = checking();
  render(CheckDataScreen, { shell });
  await fireEvent.click(await screen.findByRole("button", { name: texts.check.checkAll }));
  await waitFor(() => assert.equal(screen.queryByRole("button", { name: texts.check.stop }), null));
  assert.equal(screen.queryByText(texts.check.matches), null, "a month with nothing to look at stays folded");
  const unfold = screen.getByRole("button", { name: "1 order differs" });
  assert.ok(unfold.textContent.endsWith("▸"), "closed");
  await fireEvent.click(unfold);
  assert.ok(unfold.textContent.endsWith("▾"), "open");
  assert.ok(screen.getByText(texts.check.difference(ORDER, "variant", "Chrome,Yamah a", "Chrome,Yamaha")));
  assert.ok(screen.getByText(texts.check.foot(2)));
  // An unknown logo: Name asks it with the label page it is on.
  await fireEvent.click(screen.getByRole("button", { name: texts.check.name }));
  await waitFor(() => assert.ok(screen.getByAltText(texts.logo.page)));
  await fireEvent.click(screen.getByRole("button", { name: "J&T Express" }));
  await waitFor(() => assert.equal(screen.queryByAltText(texts.logo.page), null));
  assert.ok(screen.getByText(texts.check.named(1)), "named, not checked again");
  assert.equal(commands("check_date").filter((day) => day === "2026-09-30").length, 1);
  await waitFor(() => assert.equal(screen.getByRole("button", { name: texts.check.fixAll }).disabled, false));
  answerQuestions(() => true);
  await fireEvent.click(screen.getByRole("button", { name: texts.check.fixAll }));
  await screen.findByText(texts.check.matches);
  assert.deepEqual(commands("fix_date"), ["2026-11-23"]);
  await waitFor(() => assert.equal(screen.queryByRole("button", { name: texts.check.fixAll }), null));
});

test("a grey button says why: no date is saved, or a check runs", async () => {
  useBackend({ ...backend(), panel_dates: () => ({ dates: [] }) });
  render(CheckDataScreen, { shell: new Shell() });
  await waitFor(() => assert.equal(screen.getByRole("button", { name: texts.check.checkAll }).title, texts.check.noDates));
  cleanup();

  let done;
  useBackend({
    ...backend(),
    panel_dates: () => ({ dates: [{ date: "2026-12-01", folder: "D:/data/2026-12-01" }] }),
    check_date: () => new Promise((resolve) => (done = resolve)),
    cancel_check: () => null,
  });
  const shell = new Shell();
  shell.today = "2026-12-10";
  render(CheckDataScreen, { shell });
  const check = await screen.findByRole("button", { name: texts.check.check });
  assert.deepEqual([check.disabled, check.title], [false, ""]);
  await fireEvent.click(check);
  await waitFor(() => assert.deepEqual([check.disabled, check.title], [true, texts.check.notWhileChecking]));
  await waitFor(() => assert.ok(done));
  done({ kind: "no_batch", unknown: [], problems: [], old_format: null });
  await waitFor(() => assert.deepEqual([check.disabled, check.title], [false, ""]));
});

test("closing the page stops its check after the date being read", async () => {
  const { shell, commands } = checking();
  render(CheckDataScreen, { shell });
  await fireEvent.click(await screen.findByRole("button", { name: texts.check.checkAll }));
  cleanup();
  await new Promise((resolve) => setTimeout(resolve, 50));
  assert.deepEqual(commands("check_date"), ["2026-11-23"]);
});

test("closing the page stops a Fix after the date being checked again", async () => {
  let page;
  const { shell, commands } = checking((day) => {
    if (page.fixing && day === "2026-11-23") page.stop();
  });
  page = new CheckDataPage(shell);
  await page.load();
  await page.check();
  answerQuestions(() => true);
  await page.fix(page.toFix());
  assert.deepEqual([commands("fix_date"), commands("migrate_day")], [["2026-11-23"], []]);
  assert.deepEqual(page.toFix(), ["2026-10-26"], "the dates left can still be fixed");
});

test("a page that reads differently unfolds its date with a line each, and offers no Fix of its own", async () => {
  useBackend({
    ...backend(),
    panel_dates: () => ({ dates: [{ date: "2026-12-01", folder: "D:/data/2026-12-01" }] }),
    check_date: () => ({
      kind: "read",
      differences: [],
      unknown: [],
      pages: [NEW_ORDER, NO_ORDER],
      problems: [],
      old_format: null,
    }),
  });
  const shell = new Shell();
  shell.today = "2026-12-10";
  render(CheckDataScreen, { shell });
  await fireEvent.click(await screen.findByRole("button", { name: texts.check.checkAll }));
  const line = await screen.findByRole("button", { name: "2 pages read differently now" });
  assert.equal(screen.queryByRole("button", { name: texts.check.fix }), null, "Fix leaves them as saved");
  assert.equal(screen.queryByRole("button", { name: texts.check.fixAll }), null);
  await fireEvent.click(line);
  assert.ok(screen.getByText(texts.check.page(NEW_ORDER)));
  assert.ok(screen.getByText(texts.check.page(NO_ORDER)));
});

test("opened for a date it checks that date and stays, a changed file named", async () => {
  for (const [found, line] of [
    [{ kind: "no_batch", problems: [], old_format: null }, /^No batch$/],
    [{ kind: "changed", files: ["label-pages.csv"], problems: [], old_format: null }, /^Changed outside the app: label-pages\.csv\./],
  ]) {
    const calls = useBackend({
      ...backend(),
      panel_dates: () => ({ dates: [{ date: "2026-11-23", folder: "D:/data/2026-11-23" }] }),
      check_date: () => found,
      cancel_check: () => undefined,
    });
    const shell = new Shell();
    shell.showCheckData("2026-11-23");
    render(CheckDataScreen, { shell });
    await waitFor(() => assert.ok(calls.some((call) => call.command === "check_date")));
    await screen.findByText(line);
    assert.equal(shell.overlay, "check-data");
    assert.equal(shell.toCheck, null, "opened by hand it checks nothing on its own");
    cleanup();
  }
});
