// The app shell's state and commands, with a faked back end: which screen each step opens, what it
// keeps of a batch and what it asks the owner before dropping one.
//
// Run in `app/`: `npm test`.

import { test, vi } from "vitest";
import assert from "node:assert/strict";

import { useBackend, emitEvent } from "./backend.mjs";
import { Shell, backend, overview, read } from "./shellKit.mjs";
import { answerQuestions } from "./answers.mjs";
import { batchView, copy, planView, repeated } from "./fixtures.ts";
import { texts } from "../src/texts.ts";
import { access } from "../src/lib/readOnly.svelte.ts";

test("starting the shell loads the folder, today and the day's overview", async () => {
  const calls = useBackend(
    backend({
      start_info: () => ({
        today: "2026-10-07",
        exe_dir: "C:/Packing",
        data_folder: "C:/Data",
        version: "0.1",
        problem: null,
        read_only: false,
      }),
      panel_dates: () => ({ dates: [{ date: "2026-10-07" }, { date: "2026-10-06" }] }),
      about: () => ({ version: "0.1", pdfium: "140.0", schemas: [{ file: "day.toml", schema: "3.0" }] }),
    }),
  );
  const shell = new Shell();
  assert.equal(shell.ready, false, "nothing is shown before the load");
  assert.equal(shell.needsFolder, true, "the start prompt shows until the folder is known");

  await shell.load();
  assert.equal(shell.ready, true);
  assert.equal(shell.today, "2026-10-07", "the day being shown is today");
  assert.equal(shell.day, "2026-10-07");
  assert.equal(shell.exeDir, "C:/Packing");
  assert.equal(shell.dataFolder, "C:/Data");
  assert.equal(shell.version, "0.1", "the title bar's version");
  assert.equal(shell.needsFolder, false, "the start prompt is gone");
  assert.deepEqual(shell.panel.dates.map((row) => row.date), ["2026-10-07", "2026-10-06"]);
  assert.equal(shell.overview.totals.batches, 2, "the overview is today's");
  assert.equal(shell.about.pdfium, "140.0");
  assert.equal(shell.error, null);
  assert.equal(shell.overlay, null);
  assert.deepEqual(
    calls.map((call) => call.command),
    ["start_info", "panel_dates", "day_overview", "about", "delete_output_pdfs_after_days"],
    "the archive at start asks whether it is on",
  );
  assert.deepEqual(calls[2].args, { day: "2026-10-07" });
  assert.deepEqual(calls[1].args, { months: ["2026-10"] }, "at start only the current month is read");

  // A month unfolded is asked for; folded again, it is not.
  const panelAsks = () => calls.filter((call) => call.command === "panel_dates").map((call) => call.args.months);
  await shell.panelList.toggle({ key: "2026-09", startsOpen: false });
  assert.deepEqual(panelAsks().at(-1), ["2026-10", "2026-09"]);
  await shell.panelList.toggle({ key: "2026-09", startsOpen: false });
  await shell.panelList.toggle({ key: "2026-10", startsOpen: true });
  assert.equal(panelAsks().length, 2, "folding asks for nothing");
  await shell.refreshPanel();
  assert.deepEqual(panelAsks().at(-1), ["2026-10"], "of the folded months only today's is read");

  // No folder yet: the start prompt stays and the day is not loaded.
  const noFolder = useBackend(backend({ start_info: () => ({ today: "2026-10-08", exe_dir: "", data_folder: null, version: "0.1", problem: null, read_only: false }) }));
  const prompt = new Shell();
  await prompt.load();
  assert.equal(prompt.needsFolder, true);
  assert.equal(prompt.dataFolder, null);
  assert.equal(prompt.day, "2026-10-08");
  assert.equal(noFolder.length, 1, "no folder: only `start_info` was asked");
});

test("a new batch goes New batch → Plan → Save → the day screen", async () => {
  const calls = useBackend(backend());
  const shell = new Shell();
  shell.savedMessage = "an older save";

  // *New batch* from the day screen.
  shell.batch.start();
  assert.equal(shell.screen, "new-batch");
  assert.equal(shell.overlay, null);
  assert.deepEqual(shell.batch.files, []);
  assert.equal(shell.batch.redo, null, "a new batch, not an amend");
  assert.equal(shell.savedMessage, null, "the older line is gone");

  // *Read labels* stays on the file list with the draft open; **Continue** goes on.
  const plan = read();
  shell.batch.onPlan(plan);
  assert.equal(shell.screen, "new-batch");
  shell.batch.toPlan();
  assert.equal(shell.screen, "plan");
  assert.equal(shell.batch.read, plan);
  assert.equal(shell.batch.open, true);
  assert.equal(shell.overlay, null);

  // *Back* shows the file list again with the draft kept.
  shell.batch.back();
  assert.equal(shell.screen, "new-batch");
  assert.equal(shell.batch.open, true, "the draft is kept, so a read is not repeated");

  // *Save batch* returns to the day screen and reports the batch.
  shell.batch.onPlan(plan);
  await shell.batch.onSaved({ batch: 1, pdfs: 2, saved: true, errors: [], warnings: [], after_save: [] });
  assert.equal(shell.screen, "day");
  assert.equal(shell.batch.open, false, "the draft is gone");
  assert.equal(shell.batch.read, null);
  assert.deepEqual(shell.batch.files, []);
  assert.equal(shell.overlay, null);
  assert.equal(shell.savedMessage, texts.day.saved(1, 2), "the green line names the batch");
  assert.equal(calls.filter((call) => call.command === "day_overview").length, 1, "the day was recounted");
  clearTimeout(shell.savedTimer);

  // A second save replaces the line and its earlier timer.
  shell.batch.start();
  shell.batch.onPlan(plan);
  await shell.batch.onSaved({ batch: 2, pdfs: 1, saved: true, errors: [], warnings: [], after_save: ["output\\1 summary.pdf is open in another program"] });
  assert.equal(shell.savedMessage, texts.day.saved(2, 1));
  assert.equal(shell.error, "output\\1 summary.pdf is open in another program", "a move after the commit is reported");
  shell.error = "";
  clearTimeout(shell.savedTimer);
  shell.closeOverlay();
  assert.equal(shell.overlay, null, "an overlay that is not open stays closed");

  // *Cancel* on the file list leaves the batch without asking: nothing is open.
  shell.batch.start();
  await shell.batch.cancel();
  assert.equal(shell.screen, "day");
  assert.equal(shell.batch.open, false);
  assert.equal(calls.some((call) => call.command === "discard_draft"), false);
});

test("Cancel on the file list asks before the files listed are let go; a no keeps them; Cancel amend asks nothing", async () => {
  const calls = useBackend({ ...backend(), discard_draft: () => undefined });
  const discarded = () => calls.filter(({ command }) => command === "discard_draft").length;
  const answers = [false, true];
  const asked = answerQuestions(() => answers.shift());
  const shell = new Shell();
  shell.batch.start();
  shell.batch.files = [{ path: "C:/labels/a.pdf" }];
  await shell.batch.cancel();
  assert.deepEqual([shell.screen, shell.batch.files.length, discarded()], ["new-batch", 1, 0], "no");
  await shell.batch.cancel();
  assert.deepEqual([shell.screen, shell.batch.files.length, discarded()], ["day", 0, 1], "yes");
  assert.deepEqual(asked, Array(2).fill(texts.day.askDiscardDraft));

  shell.batch.redo = 2;
  shell.batch.onPlan(read());
  shell.batch.toPlan();
  await shell.batch.cancelAmend();
  assert.deepEqual([shell.screen, asked.length], ["day", 2]);
});

test("New batch on a date ahead of today asks first; a no stays on the Day screen", async () => {
  useBackend(backend());
  const answers = [false, true];
  const asked = answerQuestions(() => answers.shift());
  const shell = new Shell();
  shell.today = "2026-10-06";
  shell.day = "2026-10-07";

  await shell.batch.start();
  assert.equal(shell.screen, "day", "no: nothing starts");
  await shell.batch.start();
  assert.equal(shell.screen, "new-batch", "yes: the batch starts on the open date");
  assert.equal(shell.day, "2026-10-07");
  assert.deepEqual(asked, [
    texts.day.askNotToday("Wed, 7 Oct 2026", "Tue, 6 Oct 2026"),
    texts.day.askNotToday("Wed, 7 Oct 2026", "Tue, 6 Oct 2026"),
  ]);
  assert.deepEqual(asked[0], {
    title: "Are you sure? Wed, 7 Oct 2026 is not today.",
    body: "Today is Tue, 6 Oct 2026. This adds the new batch to a future date.",
    bold: "future date",
    warning: true,
    ok: "Add",
  });

  await shell.batch.cancel();
  shell.day = shell.today;
  await shell.batch.start();
  assert.equal(shell.screen, "new-batch");
  assert.equal(asked.length, 2, "today asks nothing");

  // A past date's New batch is offered only with **Read only** off, so it asks nothing; opening a date
  // locks it again.
  await shell.batch.cancel();
  shell.today = "2026-10-08";
  shell.day = "2026-10-07";
  access.edited = "2026-10-07";
  await shell.batch.start();
  assert.deepEqual([shell.screen, asked.length], ["new-batch", 2]);
  await shell.batch.cancel();
  assert.equal(access.pastLocked(shell.day, shell.today), false, "the same opening stays as it was switched");
  await shell.openDate("2026-10-07");
  assert.equal(access.pastLocked(shell.day, shell.today), true);
});

test("leaving an open batch asks before dropping it, and a refused answer stays", async () => {
  let discard = 0;
  useBackend(
    backend({
      discard_draft: () => {
        discard += 1;
      },
    }),
  );
  // The first answer is *Cancel*, the others are yes.
  const confirmations = answerQuestions(() => confirmations.length !== 1);

  // The owner says no: the batch and its screen stay.
  const open = new Shell();
  open.batch.onPlan(read());
  open.screen = "plan";
  await open.navigate("settings");
  assert.equal(open.overlay, "settings", "an overlay opens over the batch without asking");
  assert.equal(confirmations.length, 0);

  // A read that ends under the open screen leaves it, with what is typed in it.
  open.batch.onPlan(read());
  assert.equal(open.overlay, "settings");
  open.screen = "plan";

  await open.openDate("2026-10-06");
  assert.equal(confirmations[0], texts.day.askDiscardDraft);
  assert.equal(open.screen, "plan", "the refused answer changes nothing");
  assert.equal(open.batch.open, true);
  assert.equal(discard, 0, "the draft is kept");

  // The owner says yes: the draft is discarded and the chosen date's Day screen shows.
  await open.openDate("2026-10-06");
  assert.equal(discard, 1, "the open draft is discarded once");
  assert.equal(open.batch.open, false);
  assert.equal(open.screen, "day");
  assert.equal(open.day, "2026-10-06");
  assert.equal(open.overlay, null);
  clearTimeout(open.savedTimer);
});

test("the panel can be hidden and shown", () => {
  const shell = new Shell();
  assert.equal(shell.panelShown, true, "the panel is shown at every start");
  shell.togglePanel();
  assert.equal(shell.panelShown, false);
  shell.togglePanel();
  assert.equal(shell.panelShown, true);
});

test("an Accounts overlay opens over the batch, and a date of it opens the Day screen", async () => {
  useBackend(backend());
  answerQuestions(() => true);
  const shell = new Shell();
  shell.navigate("shops");
  assert.equal(shell.overlay, "shops");
  await shell.openDate("2026-10-05");
  assert.deepEqual([shell.overlay, shell.screen, shell.day], [null, "day", "2026-10-05"]);
});

test("Amend reads the batch's own files and opens the Plan with that batch", async () => {
  const shell = new Shell();
  let during = null;
  const calls = useBackend(
    backend({
      start_amend: (args) => {
        assert.deepEqual(args, { day: "2026-10-07", batch: 3 });
        // The read reports its progress while it runs; the shell shows it on the day screen.
        emitEvent("read-progress", { page: 3, pages: 24 });
        during = shell.batch.amendReading;
        return { batch: 3, files: [], read: read({ amend: 3, plan: planView([], { sort_rule: "ramadhan" }) }) };
      },
    }),
  );
  shell.day = "2026-10-07";
  shell.savedMessage = "Batch 2 saved";
  await shell.batch.amend(batchView(3, { sort_rule: "ramadhan" }));

  assert.equal(shell.screen, "plan", "the Plan screen opens at once");
  assert.equal(shell.batch.redo, 3, "the batch being redone");
  assert.equal(shell.batch.read.amend, 3);
  assert.equal(shell.batch.open, true);
  assert.equal(shell.savedMessage, null, "the older green line is gone");
  assert.equal(shell.batch.amending, false, "the read is finished");
  assert.equal(shell.batch.amendReading, null, "the progress line is cleared when the Plan opens");
  assert.deepEqual(during, { page: 3, pages: 24 }, "and it was shown while the read ran");
  assert.deepEqual(shell.batch.files, []);
  assert.equal(shell.overlay, null);
  assert.equal(calls.filter((call) => call.command === "start_amend").length, 1);
  assert.equal(calls.filter((call) => call.command === "plugin:event|listen").length, 1, "the read's progress is listened to");
  assert.equal(calls.filter((call) => call.command === "plugin:event|unlisten").length, 1, "and the listener is released");
  assert.equal(calls.filter((call) => call.command === "day_overview").length, 0);

  // A failed amend reports it and leaves the day screen alone.
  useBackend(
    backend({
      start_amend: () => {
        throw "no batch to redo";
      },
    }),
  );
  const failing = new Shell();
  failing.day = "2026-10-07";
  await failing.batch.amend({
    batch: 3,
    time: "09:12",
    amended: false,
    sort_rule: "ramadhan",
    files: 2,
    orders: 23,
    accounts: [{ account: "Toko Alfa", orders: 23 }],
    left_out: [],
    left_out_pages: [],
    inputs_missing: [],
    inputs_changed: [],
    pdfs: [],
    summary: "3 summary.pdf",
    summary_missing: false,
    warnings: [],
    errors: [],
    folder: "C:/Data/Toko Contoh/2026-10-07/output",
  });
  assert.equal(failing.error, "no batch to redo");
  assert.equal(failing.screen, "day", "the screen stays on the day");
  assert.equal(failing.batch.amending, false, "and nothing is read any more");
});

test("every read stays on the file list until it goes on to the plan, and comes back to it", () => {
  useBackend(backend());
  const shell = new Shell();
  shell.screen = "new-batch";
  const repeats = [repeated("580000000000000001", [copy(1, 1), copy(2, 2)])];
  shell.batch.onPlan(read({ repeats }));
  assert.equal(shell.screen, "new-batch", "the repeats are settled under the file list");
  assert.equal(shell.batch.open, true);
  shell.batch.onPicked(read({ repeats, orders: 22 }));
  assert.equal(shell.batch.read.orders, 22, "a pick recounts the read");
  shell.batch.toPlan();
  assert.equal(shell.screen, "plan");
  shell.batch.back();
  assert.equal(shell.screen, "new-batch", "Back and Change on the Plan screen");
  assert.equal(shell.batch.open, true, "Back keeps the draft");
  shell.batch.onPlan(read({ repeats: [] }));
  assert.equal(shell.screen, "new-batch", "no repeat: still the file list, for Check");
});

test("a saved sort rule rebuilds the open plan, which the Plan screen opens again on", async () => {
  const calls = useBackend(
    backend({ plan: () => planView([], { no_groups: true, sort_rule: "harian" }) }),
  );
  const shell = new Shell();
  await shell.batch.refreshPlan();
  assert.equal(calls.length, 0, "no batch open: nothing to rebuild");
  shell.batch.onPlan(read());
  await shell.batch.refreshPlan();
  assert.deepEqual(calls.at(-1), { command: "plan", args: { edits: [] } });
  assert.equal(shell.batch.read.plan.sort_rule, "harian");
  assert.equal(shell.batch.planVersion, 1);
  shell.navigate("sort-rules");
  assert.equal(shell.overlay, "sort-rules");
});

test("files chosen and not read yet are asked about before another date opens", async () => {
  useBackend(backend({ discard_draft: () => null }));
  const answers = [false, true];
  const asked = answerQuestions(() => answers.shift());
  const shell = new Shell();
  shell.today = shell.day = "2026-10-07";
  await shell.batch.start();
  await shell.openDate("2026-10-06");
  assert.deepEqual([asked.length, shell.day], [0, "2026-10-06"], "nothing chosen: nothing to ask");

  shell.day = "2026-10-07";
  await shell.batch.start();
  shell.batch.files = [{ path: "C:/labels/a.pdf" }];
  await shell.openDate("2026-10-06");
  assert.deepEqual([asked[0], shell.day, shell.screen], [texts.day.askDiscardDraft, "2026-10-07", "new-batch"]);
  await shell.openDate("2026-10-06");
  assert.deepEqual([shell.day, shell.screen, shell.batch.files], ["2026-10-06", "day", []]);
});

test("another date opened while an amend reads lets the amend go", async () => {
  let finish;
  const calls = useBackend(
    backend({
      start_amend: () => new Promise((resolve) => (finish = resolve)),
      discard_draft: () => null,
    }),
  );
  answerQuestions(() => true);
  const shell = new Shell();
  shell.today = shell.day = "2026-10-07";
  const amending = shell.batch.amend({ batch: 2, sort_rule: "Default" });
  await vi.waitFor(() => assert.ok(finish));
  await shell.openDate("2026-10-06");
  finish({ batch: 2, files: [], read: {} });
  await amending;
  assert.deepEqual([shell.screen, shell.day, shell.batch.open, shell.batch.amending], ["day", "2026-10-06", false, false]);
  assert.equal(calls.filter(({ command }) => command === "discard_draft").length, 1, "the back end ends the read");
});

test("the open date pressed again keeps its amend reading; New batch's read is let go with the batch", async () => {
  let finish;
  const calls = useBackend(
    backend({ start_amend: () => new Promise((resolve) => (finish = resolve)), discard_draft: () => null }),
  );
  const shell = new Shell();
  shell.today = shell.day = "2026-10-07";
  const amending = shell.batch.amend({ batch: 2, sort_rule: "Default" });
  await vi.waitFor(() => assert.ok(finish));
  await shell.openDate("2026-10-07");
  assert.equal(shell.batch.readsLabels, true);
  finish({ batch: 2, files: [], read: read() });
  await amending;
  assert.equal(shell.screen, "plan", "the amend goes on");
  assert.equal(shell.batch.readsLabels, false);

  await shell.batch.cancel();
  await shell.batch.start();
  shell.batch.files = [{ path: "C:/labels/a.pdf" }];
  shell.batch.reading = true;
  const before = calls.filter(({ command }) => command === "discard_draft").length;
  await shell.openDate("2026-10-06");
  assert.equal(calls.filter(({ command }) => command === "discard_draft").length, before + 1, "its read ends with it");
  assert.equal(shell.batch.readsLabels, false);
});
