// Cleanup against the faked back end: the question names the dates as spans, the PDFs and their
// size, what stays and what goes; more than one date shows its progress; a PDF that stayed is named;
// at start the output PDFs of the dates older than Settings' number go without a question; the Cleanup
// page ticks dates (one, a Shift range, a month), deletes their output PDFs or all their PDFs, and
// Settings turns the number on and off; read-only, it changes nothing.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend, emitEvent } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { answerQuestions } from "./answers.mjs";
import { texts } from "../src/texts.ts";

const { ArchivePage } = await import("../src/lib/archivePage.svelte.ts");
const { ArchiveAuto } = await import("../src/lib/archiveAuto.svelte.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { formatDateRuns } = await import("../src/dates.ts");

const MB = 1024 * 1024;
const THREE = { dates: ["2026-09-01", "2026-09-02", "2026-09-03"], pdfs: 30, bytes: 210 * MB };

// A date of the page; `archive` is what archiving it deletes, `null` without a tick; `outputs` what
// *Output PDFs only* deletes.
const row = (date, archive = { pdfs: 4, bytes: 70 * MB }, extra = {}) => ({
  date,
  today: false,
  orders: 12,
  size_bytes: 80 * MB,
  archived: false,
  outputs_removed: false,
  input_pdfs: 2,
  output_pdfs: 5,
  input_bytes: 20 * MB,
  output_bytes: 50 * MB,
  data_bytes: 4 * MB,
  other_bytes: 6 * MB,
  archive,
  outputs: archive && { pdfs: 3, bytes: 50 * MB },
  ...extra,
});
const PAGE = {
  total_bytes: 3.2 * 1024 * MB,
  dates: [
    row("2026-11-27", null, { today: true }),
    row("2026-11-26"),
    row("2026-10-27"),
    row("2026-10-26", null, { archived: true }),
    row("2026-10-25", undefined, { outputs: null, outputs_removed: true }),
    row("2026-10-24"),
  ],
};

// A shell whose back end archives the asked dates, sending a step for each; `left` names the PDFs
// that stay.
function archiving({ preview = THREE, left = [], days = null } = {}) {
  let shell;
  const shown = [];
  const calls = useBackend({
    ...backend(),
    archive_preview: () => preview,
    delete_output_pdfs_after_days: () => days,
    set_delete_output_pdfs_after_days: () => undefined,
    archive_page: () => PAGE,
    archive_scope: (args) => {
      const dates = args.scope.kind === "dates" ? args.scope.dates : preview.dates;
      dates.forEach((date, i) => {
        emitEvent("archive-step", { date, number: i + 1, of: dates.length });
        shown.push(shell.working);
      });
      return { cleaned: dates, left };
    },
  });
  shell = new Shell();
  shell.day = "2026-10-07";
  const commands = (name) => calls.filter((call) => call.command === name);
  return { shell, calls, commands, shown };
}

test("the dates are told as spans: a gap only where a date that holds the PDFs is left", () => {
  const among = ["2026-11-24", "2026-11-25", "2026-11-26", "2026-11-27", "2026-11-28", "2026-11-30", "2026-12-01"];
  assert.deepEqual(
    [
      formatDateRuns(["2026-11-26"], among),
      formatDateRuns(["2026-11-24", "2026-11-25", "2026-11-26"], among),
      formatDateRuns(["2026-11-24", "2026-11-25", "2026-11-28", "2026-12-01"], among),
      formatDateRuns(["2026-11-28", "2026-11-30", "2026-12-01"], among),
      formatDateRuns(["2026-11-24", "2026-11-26", "2026-11-28", "2026-12-01"], among),
      formatDateRuns(["2026-12-30", "2027-01-02"], ["2026-12-30", "2027-01-02"]),
      formatDateRuns(["2026-12-30", "2027-01-03"], ["2026-12-30", "2027-01-02", "2027-01-03"]),
      formatDateRuns([], among),
    ],
    [
      "26 Nov 2026",
      "24–26 Nov 2026",
      "24–25 Nov, 28 Nov, 1 Dec 2026",
      "28 Nov – 1 Dec 2026",
      "24 Nov – 1 Dec 2026 (4 of 7 dates)",
      "30 Dec 2026 – 2 Jan 2027",
      "30 Dec 2026, 3 Jan 2027",
      "",
    ],
  );
});

test("more than one date shows its progress, a PDF that stayed is named, and the panel follows", async () => {
  const left = [{ date: "2026-09-02", file: "1 Input 01 abc.pdf" }];
  const { shell, shown, commands } = archiving({ left });
  await shell.archiving.run({ kind: "dates", dates: THREE.dates, what: "all" });
  assert.deepEqual(
    shown,
    THREE.dates.map((date, i) => texts.archive.progress("all", date, i + 1, 3)),
  );
  assert.equal(shell.working, null);
  assert.equal(shell.writing, false);
  assert.equal(shell.error, texts.archive.left("all", left));
  assert.equal(commands("panel_dates").length, 1);
  assert.equal(commands("day_overview").length, 1);

  const one = archiving();
  await one.shell.archiving.run({ kind: "dates", dates: ["2026-09-01"], what: "all" });
  assert.deepEqual(one.shown, [null], "one date shows no progress");
});

test("the progress counts dates, not PDFs", () => {
  assert.deepEqual(
    ["outputs", "all"].map((what) => texts.archive.progress(what, "2026-12-24", 2, 3)),
    ["Deleting output PDFs: date 2 of 3 (Thu, 24 Dec 2026)", "Deleting PDFs: date 2 of 3 (Thu, 24 Dec 2026)"],
  );
});

test("a PDF that stayed is named with its date, and where it can be deleted then", () => {
  const one = [{ date: "2026-12-24", file: "2-A Shoes x34.pdf" }];
  const two = [...one, { date: "2026-12-30", file: "2-B Mirrors x12.pdf" }];
  assert.deepEqual(
    [texts.archive.left("outputs", one), texts.archive.left("all", one), texts.archive.left("outputs", two)],
    [
      "2-A Shoes x34.pdf of Thu, 24 Dec 2026 was not deleted because it is open in another program. Close it, then delete it in Cleanup.",
      "2-A Shoes x34.pdf of Thu, 24 Dec 2026 was not deleted because it is open in another program. Close it, then delete it in the date's folder.",
      "These PDFs were not deleted because they are open in another program: 2-A Shoes x34.pdf (Thu, 24 Dec 2026), 2-B Mirrors x12.pdf (Wed, 30 Dec 2026). Close them, then delete them in Cleanup.",
    ],
  );
});

test("at start the output PDFs of the dates older than the number go without a question; read-only, nothing", async () => {
  const off = archiving();
  await off.shell.archiving.atStart();
  assert.equal(off.commands("archive_scope").length, 0, "off");

  const on = archiving({ days: 30 });
  const asked = answerQuestions(() => true);
  await on.shell.archiving.atStart();
  assert.deepEqual(on.commands("archive_scope")[0].args.scope, { kind: "older_than", days: 30 });
  assert.deepEqual(asked, []);

  const readOnly = archiving({ days: 30 });
  access.readOnly = true;
  await readOnly.shell.archiving.atStart();
  access.readOnly = false;
  assert.equal(readOnly.commands("delete_output_pdfs_after_days").length, 0);
});

test("a tick only on a date that holds a PDF; Shift ticks a range, a month tick its dates", async () => {
  const { shell } = archiving();
  const page = new ArchivePage(shell.archiving);
  await page.load();
  assert.equal(page.view.dates.length, 6);

  page.tick("2026-11-27", false);
  page.tick("2026-10-26", false);
  assert.deepEqual(page.ticked, [], "today and an archived date have no tick");

  page.tick("2026-11-26", false);
  page.tick("2026-10-24", true);
  assert.deepEqual(
    page.ticked,
    ["2026-11-26", "2026-10-27", "2026-10-25", "2026-10-24"],
    "the archived date is passed over",
  );
  assert.deepEqual(
    page.foot(),
    { dates: 4, spans: { range: "24 Oct – 26 Nov 2026", between: null }, bytes: 4 * 70 * MB },
    "the date whose PDFs were all deleted breaks no span",
  );
  page.tick("2026-10-27", false);
  assert.deepEqual(page.ticked, ["2026-11-26", "2026-10-25", "2026-10-24"], "a click clears");

  const october = PAGE.dates.filter((one) => one.date.startsWith("2026-10"));
  assert.equal(page.monthTicked(october), false);
  page.tickMonth(october);
  assert.equal(page.monthTicked(october), true);
  page.tickMonth(october);
  assert.deepEqual(page.ticked, ["2026-11-26"], "a ticked month clears its dates");
  assert.equal(page.monthTicked([PAGE.dates[0]]), false, "a month with nothing to tick");
});

test("Delete All PDFs asks first, deletes the ticked dates' PDFs and reads the page again", async () => {
  const { shell, commands } = archiving();
  const page = new ArchivePage(shell.archiving);
  await page.load();
  page.tick("2026-10-25", false);
  page.tick("2026-10-24", false);

  const asked = answerQuestions(() => false);
  await page.remove("all");
  assert.deepEqual(asked, [texts.archive.ask("all", 2, "24–25 Oct 2026", 8, "140 MB")]);
  assert.equal(commands("archive_scope").length, 0, "cancelled");

  answerQuestions(() => true);
  await page.remove("all");
  assert.deepEqual(commands("archive_scope")[0].args.scope, {
    kind: "dates",
    dates: ["2026-10-25", "2026-10-24"],
    what: "all",
  });
  assert.deepEqual(page.ticked, []);
  assert.equal(commands("archive_page").length, 2);
});

test("Delete Output PDFs deletes from the ticked dates that hold one, asking with those", async () => {
  const { shell, commands } = archiving();
  const page = new ArchivePage(shell.archiving);
  await page.load();
  page.tick("2026-10-25", false);
  page.tick("2026-10-24", false);
  assert.deepEqual(page.chosen("outputs"), { dates: ["2026-10-24"], pdfs: 3, bytes: 50 * MB }, "25 Oct has none");

  const asked = answerQuestions(() => true);
  await page.remove("outputs");
  assert.deepEqual(asked, [texts.archive.ask("outputs", 1, "24 Oct 2026", 3, "50 MB")]);
  assert.deepEqual(commands("archive_scope")[0].args.scope, {
    kind: "dates",
    dates: ["2026-10-24"],
    what: "outputs",
  });
  assert.deepEqual(page.ticked, []);
  assert.deepEqual(
    page.sums(PAGE.dates.slice(1, 3)),
    {
      orders: 24,
      input_pdfs: 4,
      output_pdfs: 10,
      input_bytes: 40 * MB,
      output_bytes: 100 * MB,
      data_bytes: 8 * MB,
      other_bytes: 12 * MB,
      size_bytes: 160 * MB,
    },
    "a folded month's sums",
  );
});

test("Settings' number asks with the output PDFs question, keeps at least one day, and Off removes it", async () => {
  const { shell, commands } = archiving();
  const page = new ArchiveAuto(shell.archiving);
  await page.load();
  assert.deepEqual([page.auto, page.days], [false, 31]);

  const asked = answerQuestions(() => false);
  await page.turn(true);
  assert.deepEqual(asked, [texts.archive.ask("outputs", 3, "1–3 Sept 2026", 30, "210 MB")]);
  assert.equal(commands("set_delete_output_pdfs_after_days").length, 0, "cancelled, nothing is written");
  assert.equal(page.auto, false);

  answerQuestions(() => true);
  await page.turn(true);
  assert.deepEqual(commands("set_delete_output_pdfs_after_days")[0].args, { days: 31 });
  assert.deepEqual(commands("archive_scope")[0].args.scope, { kind: "older_than", days: 31 });
  assert.equal(page.auto, true);

  await page.changeDays(0);
  assert.deepEqual(commands("set_delete_output_pdfs_after_days")[1].args, { days: 1 }, "at least one day");
  await page.changeDays(Number.NaN);
  assert.equal(page.days, 31);

  await page.turn(false);
  assert.deepEqual(commands("set_delete_output_pdfs_after_days").at(-1).args, { days: null });
  assert.equal(page.auto, false);
});

test("Settings: a number that could not be written says so before the reason", async () => {
  const { shell } = archiving();
  const refused = "Cannot use D:\\Packing\\packing-data\\app.toml: Access is denied.";
  useBackend({
    ...backend(),
    archive_preview: () => ({ dates: [], pdfs: 0, bytes: 0 }),
    set_delete_output_pdfs_after_days: () => Promise.reject(refused),
  });
  const page = new ArchiveAuto(shell.archiving);
  for (const on of [true, false]) {
    page.auto = !on;
    await page.turn(on);
    assert.equal(page.error, texts.archive.notSaved(refused));
    assert.equal(page.auto, !on, "it stays as it was");
  }
});

test("Settings: Off pressed while a typed number is still looked at stays off", async () => {
  let answer;
  const { shell, commands } = archiving();
  const calls = useBackend({
    ...backend(),
    archive_preview: () => new Promise((resolve) => (answer = resolve)),
    set_delete_output_pdfs_after_days: () => undefined,
  });
  const asked = answerQuestions(() => true);
  const page = new ArchiveAuto(shell.archiving);
  page.auto = true;
  const typed = page.changeDays(5);
  await page.turn(false);
  answer({ dates: ["2026-09-01"], pdfs: 3, bytes: MB });
  await typed;
  assert.equal(page.auto, false);
  assert.deepEqual(asked, []);
  const written = calls.filter((call) => call.command === "set_delete_output_pdfs_after_days");
  assert.deepEqual(written.map((call) => call.args), [{ days: null }]);
  assert.equal(commands("archive_scope").length, 0);
});

test("read-only, nothing is ticked", async () => {
  const { shell } = archiving();
  const page = new ArchivePage(shell.archiving);
  await page.load();
  access.readOnly = true;
  page.tick("2026-11-26", false);
  page.tickMonth(PAGE.dates);
  access.readOnly = false;
  assert.deepEqual(page.ticked, []);
});

test("the page tells the dates it has read until it first shows", async () => {
  const { shell } = archiving();
  let answer;
  useBackend({ ...backend(), archive_page: () => new Promise((resolve) => (answer = resolve)) });
  const page = new ArchivePage(shell.archiving);
  const loading = page.load();
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(page.progress, null, "a moving bar until the first date is read");
  emitEvent("archive-page-progress", { done: 120, all: 365 });
  assert.deepEqual(page.progress, { done: 120, all: 365 });
  answer(PAGE);
  await loading;
  assert.equal(page.progress, null);
  emitEvent("archive-page-progress", { done: 1, all: 365 });
  assert.equal(page.progress, null, "a read again keeps the page shown");
});
