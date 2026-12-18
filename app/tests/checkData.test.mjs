// @vitest-environment jsdom

// The Check data page against the faked back end: **Check all** reads the sort rules, then every date
// newest first, and keeps what each gave; **Stop** ends the date being read, and **Check all** then
// carries on where it stopped; **Name** checks no date on its own; **Fix** asks
// first, writes the legacy order into the rules and batches with none, reads a date's labels again
// only when its orders differ, and checks it again; read-only, nothing is fixed. Then its words,
// and the page drawn: the sort rules and a date to fix unfold, and closing it stops a check.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { render, screen, fireEvent, waitFor, cleanup } from "@testing-library/svelte";

import { useBackend, emitEvent } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { answerQuestions } from "./answers.mjs";
import { texts } from "../src/texts.ts";

const { CheckDataPage, resultLine } = await import("../src/lib/checkDataPage.svelte.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { default: CheckDataScreen } = await import("../src/lib/CheckDataScreen.svelte");

const ORDER = "580000000000000001";
const VARIANT = { batch: 1, order_id: ORDER, field: "variant", saved: "Chrome,Yamah a", label: "Chrome,Yamaha" };
const TRACKING = { batch: 1, order_id: ORDER, field: "tracking_id", saved: "JY0000001234", label: "JY0000001234A" };
// A courier logo the rules do not know, on 2026-09-30.
const LOGO = { key: "0123456789abcdef", pages: 2, orders: 2, picture: null, page: "data:image/png;base64,page" };
const LEGACY = "Orders of the same content High to low, then by Order content A to Z";
// A label profile of the rules, as the Parse rules page gets it.
const profile = (name) => ({ name, courier_code: "jnt", enabled: true, logos: [], tracking_ids: [], keywords: [] });
const JNT = { code: "jnt", name: "J&T Express" };
// The logo prompt's button of J&T Express's profile.
const JNT_DEFAULT = { courier: "jnt", courier_name: "J&T Express", name: "Default" };

// A page left out before that reads as an order now, and a saved order whose page reads as a
// packing list now.
const NEW_ORDER = { batch: 1, file: "labels_1.pdf", page: 9, kind: "order", order_id: "580000000000000005", reads: null, with: null };
const NO_ORDER = { batch: 1, file: "labels_1.pdf", page: 3, kind: "no_order", order_id: ORDER, reads: "packing_list", with: null };

// A saved city with a stray space, on the archived date.
const SPACES = { batch: 1, order_id: ORDER, kind: "spaces", field: "city", value: "Kota Bandung " };

// What each saved date gives at first: one whose orders differ, one archived of an older format
// with a value to look at, one with a logo to name; the first two saved with no label order in
// batch 1.
const FOUND = {
  "2026-11-23": { kind: "read", differences: [VARIANT, TRACKING], unknown: [], no_label_order: [1] },
  "2026-10-26": { kind: "archived", no_label_order: [1], problems: [SPACES], old_format: "3.0" },
  "2026-09-30": { kind: "read", differences: [], unknown: [LOGO], no_label_order: [] },
};

// A shell whose back end lists four dates (one never saved) and one sort rule with no label order,
// and checks each date as `FOUND` says; a date read again matches its labels from then on, and one
// whose label orders were written has none missing. `onCheck` hears each date as its check starts.
function checking(onCheck = () => {}) {
  const read = new Set();
  const ordered = new Set();
  const named = new Set();
  const migrated = new Set();
  let cancelled = false;
  let rules = ["harian"];
  const calls = useBackend({
    ...backend(),
    panel_dates: () => ({
      dates: ["2026-11-24", ...Object.keys(FOUND)].map((date) => ({
        date,
        folder: date === "2026-11-24" ? null : `D:/data/${date}`,
      })),
    }),
    rules_without_label_order: () => rules,
    write_rule_orders: () => {
      rules = [];
      return null;
    },
    check_date: ({ day }) => {
      cancelled = false;
      onCheck(day);
      emitEvent("read-again-step", { pdf: 2, pdfs: 5, page: 3, pages: 24 });
      if (cancelled) return { kind: "stopped", unknown: [], no_label_order: [], problems: [], old_format: null };
      const found = { ...FOUND[day] };
      if (read.has(day)) found.differences = [];
      if (ordered.has(day)) found.no_label_order = [];
      if (migrated.has(day)) found.old_format = null;
      if (found.unknown) found.unknown = found.unknown.filter((unknown) => !named.has(unknown.key));
      return found;
    },
    cancel_read: () => {
      cancelled = true;
      return null;
    },
    rules_list: () => ({ rules: [], text: "", couriers: [{ code: "jnt", name: "J&T Express" }], draft_rule: null }),
    // The logo prompt offers the label profiles that are on.
    parse_rules: () => ({ couriers: [JNT], profiles: [profile("Default"), { ...profile("Old"), enabled: false }] }),
    courier_add: ({ edit }) => ({
      couriers: [JNT, { code: edit.code, name: edit.name }],
      profiles: [profile("Default"), { ...profile("Default"), courier_code: "jne" }],
    }),
    answer_check_logo: ({ hash, answer }) => {
      if (answer.kind !== "skip") named.add(hash);
      return null;
    },
    read_labels_again_of: ({ day }) => {
      read.add(day);
      return { written: true, errors: [] };
    },
    write_label_orders: ({ day }) => {
      ordered.add(day);
      return null;
    },
    migrate_day: ({ day }) => {
      migrated.add(day);
      return null;
    },
  });
  const shell = new Shell();
  shell.day = "2026-11-23";
  shell.today = "2026-12-10";
  const commands = (name) =>
    calls.filter((call) => call.command === name).map((call) => call.args?.day ?? call.args?.hash);
  return { shell, commands };
}

test("check reads the sort rules, then every saved date newest first, and keeps what each gave", async () => {
  const { shell, commands } = checking();
  const page = new CheckDataPage(shell);
  await page.load();
  assert.deepEqual(page.dates, ["2026-11-23", "2026-10-26", "2026-09-30"], "a date never saved is not listed");
  await page.check();
  assert.deepEqual(commands("check_date"), page.dates);
  assert.equal(page.progress, null);
  assert.deepEqual(page.rules, ["harian"]);
  assert.deepEqual(page.toFix(), ["2026-11-23", "2026-10-26"]);
  assert.equal(resultLine(page.results["2026-11-23"]), "1 order differs, no label order", "two fields of one order");
  assert.equal(resultLine(page.results["2026-10-26"]), "All PDFs deleted, 1 value to look at, older format, no label order");
  assert.equal(resultLine(page.results["2026-09-30"]), "1 courier logo to name");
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
  assert.equal(resultLine(page.results["2026-09-30"]), "Matches its labels");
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
  assert.equal(resultLine(page.results["2026-09-30"]), "Matches its labels");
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
  assert.equal(commands("rules_without_label_order").length, 1, "the sort rules were looked at already");
  await page.check();
  assert.deepEqual(commands("check_date").slice(4), page.dates, "all were checked: a new round");
  assert.equal(commands("rules_without_label_order").length, 2);
});

test("stop ends the date being read, which says so, and starts no other", async () => {
  let page;
  const { shell, commands } = checking(() => page.stop());
  page = new CheckDataPage(shell);
  await page.load();
  await page.check();
  assert.deepEqual(commands("check_date"), ["2026-11-23"]);
  assert.equal(commands("cancel_read").length, 1, "the read ends at its next page");
  assert.equal(resultLine(page.results["2026-11-23"]), "Stopped: not checked");
  assert.equal(page.results["2026-10-26"], undefined);
});

test("fix asks first, writes the legacy order in, reads labels only where orders differ; read-only, nothing", async () => {
  const { shell, commands } = checking();
  const page = new CheckDataPage(shell);
  await page.load();
  await page.check();

  const asked = answerQuestions(() => false);
  await page.fix(["2026-11-23"]);
  await page.fix([], true);
  assert.deepEqual(
    asked.map((question) => question.title),
    ["Fix Mon, 23 Nov?", "Fix 1 sort rule?"],
  );
  assert.deepEqual(commands("read_labels_again_of"), [], "nothing on Cancel");

  access.readOnly = true;
  await page.fix(page.toFix(), true);
  access.readOnly = false;
  assert.equal(asked.length, 2, "read-only asks nothing");

  const yes = answerQuestions(() => true);
  await page.fix(page.toFix(), true);
  assert.equal(yes[0].title, "Fix 2 dates and 1 sort rule?");
  assert.equal(commands("write_rule_orders").length, 1);
  assert.deepEqual(page.rules, []);
  assert.deepEqual(commands("read_labels_again_of"), ["2026-11-23"], "the archived date's labels are not read");
  assert.deepEqual(commands("write_label_orders"), ["2026-11-23", "2026-10-26"]);
  assert.deepEqual(commands("migrate_day"), ["2026-10-26"], "a date read again is written in the latest format");
  assert.equal(resultLine(page.results["2026-11-23"]), "Matches its labels");
  assert.equal(resultLine(page.results["2026-10-26"]), "All PDFs deleted, 1 value to look at", "only listed");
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

test("the words of a date's result, a difference, a missing label order and the foot", () => {
  const words = texts.check;
  const found = (kind, extra = {}) => ({ kind, unknown: [], no_label_order: [], problems: [], old_format: null, ...extra });
  for (const [said, want] of [
    [resultLine(undefined), ""],
    [resultLine({ kind: "checking", line: words.checkingPage(words.reading(2, 5, 3, 24)) }), "Checking, PDF 2 of 5, page 3 of 24"],
    [words.checkingDay("Mon, 23 Nov", null), "Checking Mon, 23 Nov"],
    [words.checkingDay("Mon, 23 Nov", words.reading(2, 5, 3, 24)), "Checking Mon, 23 Nov: PDF 2 of 5, page 3 of 24"],
    [resultLine(found("read", { differences: [] })), "Matches its labels"],
    [resultLine(found("read", { differences: [], no_label_order: [2] })), "No label order"],
    [resultLine(found("no_batch")), "No batch"],
    [resultLine(found("changed")), "Changed outside Packing: open the date"],
    [resultLine(found("input_missing", { file: "1 Input 01 2365f9d158e9.pdf" })), "Input PDF missing: 1 Input 01 2365f9d158e9.pdf"],
    [resultLine({ kind: "error", message: "the shop of order 1 is in no account" }), "the shop of order 1 is in no account"],
    [resultLine(found("not_read", { why: "batch 1 cannot be read again: a logo is not known" })), "Batch 1 cannot be read again: a logo is not known"],
    [
      resultLine(found("not_read", { why: "batch 1 cannot be read again: a logo is not known", no_label_order: [1] })),
      "Batch 1 cannot be read again: a logo is not known; no label order",
    ],
    [words.difference(ORDER, "variant", "Chrome,Yamah a", "Chrome,Yamaha"), `${ORDER} · Variant: Chrome,Yamah a → Chrome,Yamaha`],
    [words.difference(ORDER, "weight", null, "450"), `${ORDER} · Weight: (empty) → 450 g`],
    [words.difference(ORDER, "order_id", ORDER, "580000000000000009"), `${ORDER} · Order ID: ${ORDER} → 580000000000000009`],
    [resultLine(found("read", { differences: [], pages: [NEW_ORDER] })), "1 page reads differently now"],
    [resultLine(found("read", { differences: [VARIANT], pages: [NEW_ORDER, NO_ORDER] })), "1 order differs, 2 pages read differently now"],
    [words.page(NEW_ORDER), "labels_1.pdf, page 9 · Now reads as order 580000000000000005, in no group PDF"],
    [words.page({ ...NEW_ORDER, with: ORDER }), `labels_1.pdf, page 9 · Now reads as order 580000000000000005, printed with order ${ORDER}`],
    [words.page(NO_ORDER), `${ORDER} · Its page now reads as a packing list`],
    [words.page({ ...NO_ORDER, reads: "not_a_label" }), `${ORDER} · Its page now reads as no label`],
    [words.page({ ...NO_ORDER, reads: "no_order_id" }), `${ORDER} · Its page now reads as a label with no Order ID`],
    [words.page({ ...NO_ORDER, reads: "other_order" }), `${ORDER} · Its page now reads as a page of another order`],
    [words.page({ ...NO_ORDER, reads: "part_of", with: "580000000000000002" }), `${ORDER} · Its page now reads as part of order 580000000000000002`],
    [words.page({ ...NO_ORDER, reads: "copy_of", with: "580000000000000002" }), `${ORDER} · Its page now reads as a left-out copy of order 580000000000000002`],
    [words.page({ ...NO_ORDER, reads: "nothing" }), `${ORDER} · Its page now reads as no order`],
    [words.noOrder(words.batch(1), LEGACY), `Batch 1 · Label order: (none) → ${LEGACY}`],
    [resultLine(found("read", { differences: [VARIANT], unknown: [LOGO, LOGO], no_label_order: [1] })), "1 order differs, 2 courier logos to name, no label order"],
    [words.unknown(3), "Courier logo not known · 3 orders keep their courier"],
    [resultLine(found("archived", { problems: [SPACES, SPACES], old_format: "3.0" })), "All PDFs deleted, 2 values to look at, older format"],
    [words.problem(ORDER, "spaces", "city", "Kota Bandung "), `${ORDER} · City: "Kota Bandung " has stray spaces`],
    [words.problem(ORDER, "unknown_courier", null, "zzz"), `${ORDER} · Courier zzz is not in the rules`],
    [words.problem(ORDER, "pages", null, "3-9"), `${ORDER} · Pages 3-9 are not in its input PDF`],
    [words.oldFormat("3.0"), "Older format (3.0): Fix writes it as this version does"],
    [words.rulesWithout(1), "1 rule has no label order and prints in the legacy order."],
    [words.rulesWithout(2), "2 rules have no label order and print in the legacy order."],
    [words.ruleOrder(LEGACY), `(none) → ${LEGACY}`],
    [words.foot(3, 2), "3 dates and 2 sort rules to fix"],
    [words.foot(1, 0), "1 date to fix"],
    [words.askFix(3, 0, "Mon, 23 Nov").title, "Fix 3 dates?"],
    [words.askFix(1, 2, "Mon, 23 Nov").title, "Fix Mon, 23 Nov and 2 sort rules?"],
    [words.checkingOf(12, 32), "Checking dates: 12 of 32"],
    [words.fixing("Mon, 23 Nov", 1, 3), "Fixing: Mon, 23 Nov, 1 of 3"],
  ]) {
    assert.equal(said, want);
  }
});

test("the page lists the sort rules over the dates, unfolds a date to fix, and fixes them all from its foot", async () => {
  const { shell, commands } = checking();
  render(CheckDataScreen, { shell });
  await fireEvent.click(await screen.findByRole("button", { name: texts.check.checkAll }));
  await waitFor(() => assert.equal(screen.queryByRole("button", { name: texts.check.stop }), null));
  assert.equal(screen.queryByText(texts.check.matches), null, "a month with nothing to look at stays folded");
  assert.ok(screen.getByText(texts.check.rulesWithout(1)));
  assert.ok(screen.getByText("harian"));
  assert.ok(screen.getByText(texts.check.ruleOrder(LEGACY)));
  const unfold = screen.getByRole("button", { name: "1 order differs, no label order" });
  assert.ok(unfold.textContent.endsWith("▸"), "closed");
  await fireEvent.click(unfold);
  assert.ok(unfold.textContent.endsWith("▾"), "open");
  assert.ok(screen.getByText(texts.check.difference(ORDER, "variant", "Chrome,Yamah a", "Chrome,Yamaha")));
  assert.ok(screen.getByText(texts.check.noOrder("Batch 1", LEGACY)));
  assert.ok(screen.getByText(texts.check.foot(2, 1)));
  // A logo to name: Name asks it with the label page it is on.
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
  assert.ok(screen.getByText(texts.check.rulesFine));
  assert.deepEqual(commands("read_labels_again_of"), ["2026-11-23"]);
  await waitFor(() => assert.equal(screen.queryByRole("button", { name: texts.check.fixAll }), null));
});

test("closing the page stops its check after the date being read", async () => {
  const { shell, commands } = checking();
  render(CheckDataScreen, { shell });
  await fireEvent.click(await screen.findByRole("button", { name: texts.check.checkAll }));
  cleanup();
  await new Promise((resolve) => setTimeout(resolve, 50));
  assert.deepEqual(commands("check_date"), ["2026-11-23"]);
});

test("a page that reads differently unfolds its date with a line each, and offers no Fix of its own", async () => {
  useBackend({
    ...backend(),
    panel_dates: () => ({ dates: [{ date: "2026-12-01", folder: "D:/data/2026-12-01" }] }),
    rules_without_label_order: () => [],
    check_date: () => ({
      kind: "read",
      differences: [],
      unknown: [],
      pages: [NEW_ORDER, NO_ORDER],
      no_label_order: [],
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
