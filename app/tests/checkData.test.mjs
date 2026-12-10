// @vitest-environment jsdom

// The Check data page against the faked back end: **Check** reads every date newest first and
// keeps what each gave; **Stop** ends it after the date being read; **Fix** asks first, reads the
// date's labels again and checks it again; read-only, nothing is fixed. Then its words, and the
// page drawn: a date that differs unfolds its orders, and closing it stops a check.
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

// A shell whose back end lists three dates (one never saved) and checks each as `found` says;
// a date read again matches its labels from then on.
function checking(found) {
  const fixed = new Set();
  const calls = useBackend({
    ...backend(),
    panel_dates: () => ({
      dates: [
        { date: "2026-11-24", folder: null },
        { date: "2026-11-23", folder: "D:/data/2026-11-23" },
        { date: "2026-10-26", folder: "D:/data/2026-10-26" },
      ],
    }),
    check_date: ({ day }) => {
      emitEvent("read-again-step", { kind: "page", page: 3, pages: 24 });
      return fixed.has(day) ? { kind: "read", differences: [] } : found[day];
    },
    read_labels_again_of: ({ day }) => {
      fixed.add(day);
      return { written: true, errors: [] };
    },
  });
  const shell = new Shell();
  shell.day = "2026-11-23";
  const commands = (name) => calls.filter((call) => call.command === name).map((call) => call.args.day);
  return { shell, commands };
}

const FOUND = {
  "2026-11-23": { kind: "read", differences: [VARIANT, TRACKING] },
  "2026-10-26": { kind: "archived" },
};

test("check reads every saved date newest first and keeps what each gave", async () => {
  const { shell, commands } = checking(FOUND);
  const page = new CheckDataPage(shell);
  await page.load();
  assert.deepEqual(page.dates, ["2026-11-23", "2026-10-26"], "a date never saved is not listed");
  await page.check();
  assert.deepEqual(commands("check_date"), ["2026-11-23", "2026-10-26"]);
  assert.equal(page.progress, null);
  assert.deepEqual(page.differing(), ["2026-11-23"]);
  assert.equal(page.ordersDiffering(), 1, "two fields of one order");
  assert.equal(resultLine(page.results["2026-11-23"]), "1 order differs ▸");
  assert.equal(resultLine(page.results["2026-10-26"]), "Archived");
});

test("stop ends the check after the date being read", async () => {
  const { shell, commands } = checking(FOUND);
  const page = new CheckDataPage(shell);
  await page.load();
  const running = page.check();
  page.stop();
  await running;
  assert.deepEqual(commands("check_date"), ["2026-11-23"]);
  assert.equal(page.results["2026-10-26"], undefined);
});

test("fix asks first, reads the date's labels again and checks it again; read-only, nothing", async () => {
  const { shell, commands } = checking(FOUND);
  const page = new CheckDataPage(shell);
  await page.load();
  await page.check();

  const asked = answerQuestions(() => false);
  await page.fix(page.differing());
  assert.equal(asked[0].title, "Fix Mon, 23 Nov?");
  assert.deepEqual(commands("read_labels_again_of"), [], "no read on Cancel");

  access.readOnly = true;
  await page.fix(page.differing());
  access.readOnly = false;
  assert.equal(asked.length, 1, "read-only asks nothing");

  answerQuestions(() => true);
  await page.fix(page.differing());
  assert.deepEqual(commands("read_labels_again_of"), ["2026-11-23"]);
  assert.equal(resultLine(page.results["2026-11-23"]), "Matches its labels");
  assert.deepEqual(page.differing(), []);
});

test("the words of a date's result, a difference and the foot", () => {
  const words = texts.check;
  for (const [said, want] of [
    [resultLine(undefined), ""],
    [resultLine({ kind: "checking", line: words.checkingPage(3, 24) }), "Checking, page 3 of 24"],
    [resultLine({ kind: "read", differences: [] }), "Matches its labels"],
    [resultLine({ kind: "no_batch" }), "No batch"],
    [resultLine({ kind: "changed" }), "Changed outside Packing: open the date"],
    [resultLine({ kind: "input_missing", file: "1 Input 01 2365f9d158e9.pdf" }), "Label PDF missing: 1 Input 01 2365f9d158e9.pdf"],
    [resultLine({ kind: "error", message: "the shop of order 1 is in no account" }), "the shop of order 1 is in no account"],
    [words.difference(ORDER, "variant", "Chrome,Yamah a", "Chrome,Yamaha"), `${ORDER} · Variant: Chrome,Yamah a → Chrome,Yamaha`],
    [words.difference(ORDER, "weight", null, "450"), `${ORDER} · Weight: (empty) → 450 g`],
    [words.foot(17, 3), "17 orders on 3 dates differ from their labels"],
    [words.askFix(3, "Mon, 23 Nov").title, "Fix 3 dates?"],
    [words.checkingOf(12, 32), "Checking dates: 12 of 32"],
    [words.fixing("Mon, 23 Nov", 1, 3), "Fixing: Mon, 23 Nov, 1 of 3"],
  ]) {
    assert.equal(said, want);
  }
});

test("the page unfolds a date's differences and fixes them all from its foot", async () => {
  const { shell, commands } = checking(FOUND);
  shell.today = "2026-12-10";
  render(CheckDataScreen, { shell });
  await fireEvent.click(await screen.findByRole("button", { name: texts.check.check }));
  const differ = await screen.findByRole("button", { name: "1 order differs ▸" });
  await waitFor(() => assert.equal(screen.queryByRole("button", { name: texts.check.stop }), null));
  assert.equal(screen.queryByText("Archived"), null, "a month with nothing to look at stays folded");
  await fireEvent.click(differ);
  assert.ok(screen.getByText(texts.check.difference(ORDER, "variant", "Chrome,Yamah a", "Chrome,Yamaha")));
  assert.ok(screen.getByText(texts.check.foot(1, 1)));
  answerQuestions(() => true);
  await fireEvent.click(screen.getByRole("button", { name: texts.check.fixAll }));
  await screen.findByText(texts.check.matches);
  assert.deepEqual(commands("read_labels_again_of"), ["2026-11-23"]);
  assert.equal(screen.queryByRole("button", { name: texts.check.fixAll }), null);
});

test("closing the page stops its check after the date being read", async () => {
  const { shell, commands } = checking(FOUND);
  render(CheckDataScreen, { shell });
  await fireEvent.click(await screen.findByRole("button", { name: texts.check.check }));
  cleanup();
  await new Promise((resolve) => setTimeout(resolve, 50));
  assert.deepEqual(commands("check_date"), ["2026-11-23"]);
});
