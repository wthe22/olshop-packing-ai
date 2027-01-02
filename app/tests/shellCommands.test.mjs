// The shell's folder, file and printed commands, with a faked back end: what each one
// sends and what the screen keeps when the back end refuses it.
//
// Run in `app/`: `npm test`.

import { test, vi } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { dayOverview } from "./fixtures.ts";
import { Shell, backend, overview, read } from "./shellKit.mjs";
import { answerQuestions } from "./answers.mjs";
import { texts } from "../src/texts.ts";

test("the data folder: the start prompt, the program folder and a change", async () => {
  let picked = null;
  let answer = "Ok";
  let failChoose = false;
  const calls = useBackend({
    ...backend(),
    start_info: () => ({ today: "2026-10-07", exe_dir: "C:/Packing", data_folder: null, version: "0.1", problem: null, read_only: false }),
    "plugin:dialog|open": () => picked,
    use_program_folder: () => ({ data_folder: "C:/Packing", problem: null, read_only: false }),
    choose_data_folder: (args) => {
      if (failChoose) throw "the folder cannot be written to";
      return { data_folder: args.path, problem: null, read_only: false };
    },
  });
  answerQuestions(() => answer === "Ok");
  const shell = new Shell();
  await shell.load();
  assert.equal(shell.needsFolder, true, "no folder yet");
  assert.equal(shell.panel, null);

  // The dialog was dismissed: the folder is still unknown and nothing else is asked.
  await shell.chooseFolder();
  assert.equal(shell.dataFolder, null);
  assert.equal(shell.needsFolder, true);
  assert.equal(shell.busy, false, "a dismissed dialog leaves nothing busy");
  assert.equal(calls.some((call) => call.command === "choose_data_folder"), false, "a dismissed dialog chooses nothing");

  // The program's folder used: the folder is taken, the day and About load.
  await shell.useProgramFolder();
  assert.equal(shell.dataFolder, "C:/Packing");
  assert.equal(shell.needsFolder, false);
  assert.equal(shell.busy, false);
  assert.deepEqual(shell.panel.dates, [{ date: "2026-10-07" }]);
  assert.equal(shell.overview.totals.batches, 2);
  assert.equal(shell.about.version, "0.2");
  assert.deepEqual(calls.find((call) => call.command === "use_program_folder").args, {}, "no argument is sent");

  // A chosen folder replaces it.
  calls.length = 0;
  picked = "C:/Data";
  await shell.chooseFolder();
  assert.equal(shell.dataFolder, "C:/Data");
  assert.equal(shell.needsFolder, false);
  assert.deepEqual(calls.find((call) => call.command === "plugin:dialog|open").args, { options: { directory: true, multiple: false, title: texts.settings.pickFolder } });

  // *Change folder* asks first; a refused answer leaves the folder alone.
  const chosen = calls.filter((call) => call.command === "choose_data_folder").length;
  answer = "Cancel";
  picked = "C:/Elsewhere";
  await shell.changeFolder();
  assert.equal(calls.filter((call) => call.command === "plugin:dialog|open").at(-1).args.options.title, texts.settings.pickFolder);
  assert.equal(shell.dataFolder, "C:/Data", "the refused answer changes nothing");
  assert.equal(calls.filter((call) => call.command === "choose_data_folder").length, chosen, "and chooses nothing");

  answer = "Ok";
  await shell.changeFolder();
  assert.equal(shell.dataFolder, "C:/Elsewhere");
  assert.deepEqual(calls.filter((call) => call.command === "choose_data_folder").at(-1).args, { path: "C:/Elsewhere" });
  assert.ok(calls.filter((call) => call.command === "day_overview").length > 0, "the change reloads the day");

  // A folder the back end refuses: the error line shows it and the folder stays as it was.
  failChoose = true;
  picked = "C:/Broken";
  await shell.chooseFolder();
  await shell.changeFolder();
  assert.equal(shell.error, "the folder cannot be written to");
  assert.equal(shell.dataFolder, "C:/Elsewhere");
  assert.equal(shell.busy, false);
  assert.equal(shell.needsFolder, false);
});

test("the file and printed commands reach the back end", async () => {
  let fail = "";
  let late = [];
  let picked = null;
  const calls = useBackend({
    ...backend(),
    "plugin:dialog|open": () => picked,
    start_info: () => ({ today: "2026-10-07", exe_dir: "", data_folder: "C:/Data", version: "0.1", problem: null, read_only: false }),
    show_in_folder: () => {
      if (fail === "show_in_folder") throw "the folder is gone";
    },
    set_printed: () => {
      if (fail === "set_printed") throw "the batch is gone";
      return late;
    },
    revert_last: (args) => {
      if (fail === "revert_last") throw "nothing to revert";
      const folder = args.saveTo === null ? null : "D:/Kept/2026-10-07 batch 2 reverted 14.05";
      return { folder, after_save: late };
    },
  });
  const shell = new Shell();
  await shell.load();
  shell.day = "2026-10-07";

  // The folder shows in the file manager.
  await shell.openFolder("C:/Data/Toko Contoh/2026-10-07/output");
  assert.deepEqual(calls.find((call) => call.command === "show_in_folder").args, { path: "C:/Data/Toko Contoh/2026-10-07/output" });
  assert.equal(shell.error, null);

  // The **Printed** tick of one group PDF: written, and the batch's rows updated in place.
  const pdfs = [
    { group: "A", name: "Sepatu", file: "2-A Sepatu x2.pdf", orders: 2, contents: 1, printed: false, problem: null },
    { group: "B", name: "Spion", file: "2-B Spion x2.pdf", orders: 2, contents: 1, printed: true, problem: "missing" },
  ];
  const row = { batch: 2, time: "09:00", saved_at: "2026-10-07T09:00:12+07:00", sort_rule: "default", files: 2, orders: 4, left_out: [], left_out_pages: [], inputs_missing: [], inputs_changed: [], pdfs, summary: "2 summary.pdf", warnings: [], errors: [], folder: "C:/Data/Toko Contoh/2026-10-07/output" };
  const show = () => (shell.overview = dayOverview([row], { day: "2026-10-07" }));
  const ticks = () => shell.overview.batches[0].pdfs.map((pdf) => pdf.printed);
  show();
  await shell.outputs.setPrinted(row, pdfs[0], true);
  assert.deepEqual(ticks(), [true, true], "the tick is set");
  await shell.outputs.setPrinted(row, pdfs[1], false);
  assert.deepEqual(ticks(), [true, false], "and cleared");
  assert.deepEqual(calls.filter((call) => call.command === "set_printed").map((call) => call.args), [
    { day: "2026-10-07", batch: 2, group: "A", printed: true },
    { day: "2026-10-07", batch: 2, group: "B", printed: false },
  ]);

  // *Revert* asks first, then reverts the batch, its PDFs saved into a picked folder or discarded,
  // and recounts the day. Closing the folder picker reverts nothing.
  let pressed = "cancel";
  const asked = answerQuestions(() => pressed);
  const before = calls.filter((call) => call.command === "day_overview").length;
  await shell.outputs.revert(row);
  assert.deepEqual(asked, [texts.day.askRevert(2)]);
  pressed = "ok";
  await shell.outputs.revert(row);
  assert.equal(calls.some((call) => call.command === "revert_last"), false, "cancel or a closed picker reverts nothing");
  assert.deepEqual(calls.find((call) => call.command === "plugin:dialog|open").args, {
    options: { directory: true, multiple: false, title: texts.day.revertFolder(2) },
  });
  picked = "D:/Kept";
  await shell.outputs.revert(row);
  assert.equal(shell.savedMessage, texts.day.revertSaved(2, "D:/Kept/2026-10-07 batch 2 reverted 14.05"), "the line names the folder");
  pressed = "other";
  shell.savedMessage = null;
  await shell.outputs.revert(row);
  assert.equal(shell.savedMessage, null, "discarded, there is no folder to name");
  const shown = { batch: 2, saved_at: row.saved_at };
  assert.deepEqual(
    calls.filter((call) => call.command === "revert_last").map((call) => call.args),
    [
      { day: "2026-10-07", shown, saveTo: "D:/Kept" },
      { day: "2026-10-07", shown, saveTo: null },
    ],
  );
  assert.equal(calls.filter((call) => call.command === "day_overview").length, before + 2, "the day is recounted");

  // A failure of any of them shows the error line and keeps the day screen.
  for (const command of ["show_in_folder", "set_printed", "revert_last"]) {
    fail = command;
    if (command === "show_in_folder") await shell.openFolder("C:/gone");
    if (command === "set_printed") await shell.outputs.setPrinted(row, pdfs[0], true);
    if (command === "revert_last") await shell.outputs.revert(row);
    assert.notEqual(shell.error, null, `${command} reports its failure`);
    assert.equal(shell.screen, "day");
  }
  assert.equal(shell.error, "nothing to revert", "the last failure is the one shown");

  // What failed after a change was saved is shown, the change kept.
  fail = "";
  late = ["label-pages.csv is open in another program"];
  show();
  await shell.outputs.setPrinted(row, pdfs[0], true);
  assert.deepEqual([ticks()[0], shell.error], [true, late[0]]);
  shell.error = null;
  await shell.outputs.revert(row);
  assert.equal(shell.error, late[0]);
});

test("a command that fails while loading shows the error and still opens the day", async () => {
  const shell = new Shell();
  useBackend({
    start_info: () => {
      throw "the program folder cannot be read";
    },
  });
  await shell.load();
  assert.equal(shell.ready, true, "the day opens even so");
  assert.equal(shell.error, "the program folder cannot be read");
  assert.equal(shell.needsFolder, true);
  assert.equal(shell.panel, null);

  // A failing day list, day or About leaves the day usable: the list is empty and the error
  // line carries the fault.
  const partial = new Shell();
  useBackend({
    ...backend(),
    start_info: () => ({ today: "2026-10-07", exe_dir: "", data_folder: "C:/Data", version: "0.1", problem: null, read_only: false }),
    panel_dates: () => {
      throw "the day folder is unreadable";
    },
    about: () => {
      throw "pdfium is missing";
    },
    day_overview: () => {
      throw "day.toml cannot be read";
    },
  });
  await partial.load();
  assert.equal(partial.ready, true);
  assert.equal(partial.panel, null, "no panel list");
  assert.equal(partial.about, null);
  assert.equal(partial.overview, null);
  assert.equal(partial.error, "pdfium is missing", "the last failure is the one shown");
  assert.equal(partial.overviewFailed, true, "the Day screen does not say Loading, also with the error closed");

  // A program's folder that cannot be used leaves the start prompt as it was.
  const stuck = new Shell();
  useBackend({
    ...backend(),
    start_info: () => ({ today: "2026-10-07", exe_dir: "C:/Packing", data_folder: null, version: "0.1", problem: null, read_only: false }),
    use_program_folder: () => {
      throw "the program folder is read only";
    },
  });
  await stuck.load();
  await stuck.useProgramFolder();
  assert.equal(stuck.error, "the program folder is read only");
  assert.equal(stuck.dataFolder, null);
  assert.equal(stuck.needsFolder, true);
  assert.equal(stuck.busy, false);
});

test("*Open* writes a missing output again", async () => {
  const calls = useBackend({
    ...backend(),
    open_output: (args) =>
      args.file === "1 summary.pdf"
        ? { kind: "written_again", after_save: [] }
        : args.file === "1-B Spion x2.pdf"
          ? { kind: "not_kept", errors: ["page 3 of labels_1.pdf is in no output PDF."] }
          : { kind: "opened" },
  });
  const shell = new Shell();
  shell.day = "2026-10-07";

  // A file that is there opens; one written again recounts the day; a finding is shown.
  await shell.outputs.open("2026-10-07", "1-A Sepatu x2.pdf");
  assert.equal(calls.some((call) => call.command === "day_overview"), false, "nothing changed");
  await shell.outputs.open("2026-10-07", "1 summary.pdf");
  assert.deepEqual(calls.at(-1), { command: "day_overview", args: { day: "2026-10-07" } });
  await shell.outputs.open("2026-10-06", "1-B Spion x2.pdf");
  assert.equal(shell.error, texts.day.restoreFailed("1-B Spion x2.pdf", ["page 3 of labels_1.pdf is in no output PDF."]));
  assert.equal(calls.at(-1).command, "open_output", "another date's Day screen is not shown");
});

test("dates an older version saved are asked about before any date opens", async () => {
  const info = {
    today: "2026-10-07",
    exe_dir: "",
    data_folder: "C:/Data",
    version: "0.1",
    problem: null,
    read_only: false,
    migration: { to: "3.1", files: [{ date: "2026-10-07", schema: "3.0", reason: null }] },
  };
  const calls = useBackend(backend({ start_info: () => info }));
  const shell = new Shell();
  await shell.load();
  assert.equal(shell.migration.files.length, 1, "the files are named");
  assert.deepEqual(
    calls.map((call) => call.command),
    ["start_info"],
    "nothing is read or written before the answer",
  );
});

test("Migrate writes the dates again and then opens the day; files left are asked about again", async () => {
  const info = {
    today: "2026-10-07",
    exe_dir: "",
    data_folder: "C:/Data",
    version: "0.1",
    problem: null,
    read_only: false,
    migration: { to: "3.1", files: [{ date: "2026-10-07", schema: "3.0", reason: null }] },
  };
  const left = { to: "3.1", files: [{ date: "2026-10-07", schema: "3.0", reason: "it is damaged" }] };
  const answers = [left, { to: "3.1", files: [] }];
  const calls = useBackend(backend({ start_info: () => info, migrate_data: () => answers.shift() }));
  const shell = new Shell();
  await shell.load();
  await shell.migrate();
  assert.equal(shell.migrationLeft, true);
  assert.equal(shell.migration.files[0].reason, "it is damaged");
  assert.ok(!calls.some((call) => call.command === "panel_dates"), "no date opens while files are left");
  await shell.migrate();
  assert.equal(shell.migration, null);
  assert.ok(calls.some((call) => call.command === "panel_dates"), "the day opens once all are migrated");
  assert.equal(shell.busy, false);
});

test("Open in Read-only on the question opens the dates without writing them", async () => {
  const info = {
    today: "2026-10-07",
    exe_dir: "",
    data_folder: "C:/Data",
    version: "0.1",
    problem: null,
    read_only: false,
    migration: { to: "3.1", files: [{ date: "2026-10-07", schema: "3.0", reason: null }] },
  };
  const calls = useBackend(backend({ start_info: () => info, read_only: () => undefined }));
  const shell = new Shell();
  await shell.load();
  await shell.openReadOnly();
  assert.equal(shell.migration, null);
  assert.ok(calls.some((call) => call.command === "read_only"));
  assert.ok(!calls.some((call) => call.command === "migrate_data"));
  assert.ok(calls.some((call) => call.command === "panel_dates"));
});

test("a data folder that is not there: another one is chosen on its card, and its date opens", async () => {
  let picked = null;
  const calls = useBackend({
    ...backend(),
    start_info: () => ({ today: "2026-10-07", exe_dir: "", data_folder: "D:/Data", version: "0.1", problem: "D:/Data was not found.", folder_missing: true, read_only: false }),
    "plugin:dialog|open": () => picked,
    choose_data_folder: (args) =>
      args.path === "E:/Data"
        ? { data_folder: args.path, problem: "cannot create E:/Data", folder_missing: true, read_only: false }
        : { data_folder: args.path, problem: null, folder_missing: false, read_only: false },
  });
  const shell = new Shell();
  await shell.load();
  assert.deepEqual([shell.openProblem, shell.folderMissing, shell.overview], ["D:/Data was not found.", true, null]);

  // Windows' own dialog cancelled: the card stays as it is.
  await shell.chooseFolder();
  assert.deepEqual([shell.openProblem, shell.dataFolder], ["D:/Data was not found.", "D:/Data"]);

  // One that is not there either says so on the card, which offers another again.
  picked = "E:/Data";
  await shell.chooseFolder();
  assert.deepEqual([shell.openProblem, shell.folderMissing], ["cannot create E:/Data", true]);

  picked = "D:/Moved";
  await shell.chooseFolder();
  assert.deepEqual([shell.openProblem, shell.folderMissing, shell.dataFolder], [null, false, "D:/Moved"]);
  assert.ok(shell.overview, "the date is open");
  assert.ok(!calls.some((call) => call.command === "read_only"));
});

test("Change folder asks about the batch being prepared, and leaves it before the other folder opens", async () => {
  const calls = useBackend({
    ...backend(),
    "plugin:dialog|open": () => "C:/Other",
    choose_data_folder: (args) => ({ data_folder: args.path, problem: null, read_only: false }),
    discard_draft: () => null,
  });
  const answers = [true, false, true, true];
  const asked = answerQuestions(() => answers.shift());
  const shell = new Shell();
  shell.today = shell.day = "2026-10-07";
  shell.dataFolder = "C:/Data";
  await shell.batch.start();
  shell.batch.files = [{ path: "C:/labels/a.pdf" }];
  shell.batch.onPlan(read());

  await shell.changeFolder();
  assert.equal(asked[1], texts.day.askDiscardDraft);
  assert.deepEqual([shell.dataFolder, shell.screen, shell.batch.open], ["C:/Data", "new-batch", true], "a no changes nothing");

  await shell.changeFolder();
  assert.deepEqual([shell.dataFolder, shell.screen, shell.batch.open, shell.batch.files], ["C:/Other", "day", false, []]);
  const order = calls.map(({ command }) => command).filter((name) => /discard_draft|choose_data_folder/.test(name));
  assert.deepEqual(order, ["discard_draft", "choose_data_folder"]);
});

test("a date that does not open leaves nothing of the date before it on the screen", async () => {
  useBackend(
    backend({
      day_overview: ({ day }) => {
        if (day === "2026-10-06") throw "2026-10-06 does not open";
        return overview();
      },
    }),
  );
  const shell = new Shell();
  shell.today = shell.day = "2026-10-07";
  await shell.refreshOverview();
  shell.savedMessage = "Batch 2 saved";
  await shell.openDate("2026-10-06");
  assert.deepEqual([shell.overview, shell.error, shell.savedMessage], [null, "2026-10-06 does not open", null]);
});

test("a date's answer that comes after another date was opened is dropped", async () => {
  const answers = {};
  useBackend(backend({ day_overview: ({ day }) => new Promise((resolve) => (answers[day] = resolve)) }));
  const shell = new Shell();
  shell.today = shell.day = "2026-10-07";
  const [first, second] = [shell.openDate("2026-10-06"), shell.openDate("2026-10-05")];
  await vi.waitFor(() => assert.ok(answers["2026-10-05"] && answers["2026-10-06"]));
  answers["2026-10-05"](overview(5));
  answers["2026-10-06"](overview(6));
  await Promise.all([first, second]);
  assert.deepEqual([shell.day, shell.overview.totals.batches], ["2026-10-05", 5]);
});
