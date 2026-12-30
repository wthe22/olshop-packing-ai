// The shell with changes that did not finish (start.md, *A change that did not finish*), with a faked
// back end: nothing opens before the answer; **View** opens the operation's screen and asks there; a saved
// one is finished without a question; one that Packing did not leave so is checked, then discarded.
//
// Run in `app/`: `npm test`.

import { afterEach, test, vi } from "vitest";
import assert from "node:assert/strict";

import { answerQuestions } from "./answers.mjs";
import { useBackend } from "./backend.mjs";
import { Shell, backend, read } from "./shellKit.mjs";
import { access } from "../src/lib/readOnly.svelte.ts";

afterEach(() => {
  access.readOnly = false;
  access.unfinished = null;
});

const change = (operation = "save", more = {}) => ({
  name: "2026-11-23_5",
  date: "2026-11-23",
  batch: 5,
  operation,
  file: null,
  state: "interrupted",
  can_discard: true,
  ...more,
});
const info = (unfinished, migration = null) => ({
  today: "2026-11-24",
  exe_dir: "",
  data_folder: "C:/Data",
  version: "0.1",
  problem: null,
  read_only: false,
  unfinished,
  migration,
});
const result = (more = {}) => ({ errors: [], warnings: [], left_out: [], after_save: [], unfinished: [], ...more });
const migration = { to: "3.1", files: [{ date: "2026-10-07", schema: "3.0", reason: null }] };
const commands = (calls) => calls.map((call) => call.command);

// A shell started on `unfinished`, its question answered with `yes`.
async function started(unfinished, extra = {}, yes = true, older = null) {
  const calls = useBackend(backend({ start_info: () => info(unfinished, older), discard_unfinished: () => [], ...extra }));
  const asked = [];
  answerQuestions((question) => {
    asked.push(question.title);
    return yes;
  });
  const shell = new Shell();
  await shell.load();
  return { shell, calls, asked };
}

test("a change that did not finish is told of before anything opens", async () => {
  const { shell, calls } = await started([change()]);
  assert.equal(shell.unfinished.asking, true);
  assert.deepEqual(commands(calls), ["start_info"], "nothing is read or written before the answer");
});

test("View opens a save's Sort screen; Yes cancels what was left and saves again", async () => {
  const begin = { batch: 5, files: [], read: read() };
  const { shell, calls, asked } = await started([change()], { view_interrupted: () => begin });
  await shell.unfinished.view();
  assert.deepEqual(asked, ["Saving batch 5 of Mon,\u00a023\u00a0Nov\u00a02026 was interrupted"]);
  assert.deepEqual([shell.screen, shell.day, shell.batch.open], ["plan", "2026-11-23", true]);
  assert.ok(commands(calls).includes("discard_unfinished"));
  assert.ok(!commands(calls).includes("resume_unfinished"));
  assert.equal(shell.batch.takeSaveAtOnce(), true);
  assert.equal(shell.batch.takeSaveAtOnce(), false, "once");
  assert.equal(shell.unfinished.current, null);
});

test("No cancels the save and stays on the Sort screen", async () => {
  const begin = { batch: 5, files: [], read: read() };
  const { shell, calls } = await started([change()], { view_interrupted: () => begin }, false);
  await shell.unfinished.view();
  assert.equal(shell.screen, "plan");
  assert.equal(shell.batch.takeSaveAtOnce(), false);
  assert.ok(commands(calls).includes("discard_unfinished"));
});

test("a save whose input PDF is gone says that nothing was changed, and OK clears it", async () => {
  const { shell, calls, asked } = await started([change()], { view_interrupted: () => null });
  await shell.unfinished.view();
  assert.deepEqual(asked, []);
  assert.equal(shell.unfinished.current.state, "nothing_changed");
  assert.ok(!commands(calls).includes("discard_unfinished"));
  await shell.unfinished.dismiss();
  assert.equal(shell.unfinished.current, null);
});

test("another operation is asked about on its own screen and carried out again", async () => {
  const { shell, calls } = await started([change("undo")], { resume_unfinished: () => result() });
  await shell.unfinished.view();
  assert.deepEqual(calls.find((call) => call.command === "resume_unfinished").args, { name: "2026-11-23_5" });
  assert.deepEqual([shell.screen, shell.day, shell.savedMessage], ["day", "2026-11-23", "The operation was completed."]);

  const fixed = await started([change("fix")], { resume_unfinished: () => result() });
  await fixed.shell.unfinished.view();
  assert.deepEqual([fixed.shell.overlay, fixed.shell.toCheck], ["check-data", "2026-11-23"]);

  const wrong = await started([change("make_again")], { resume_unfinished: () => result({ errors: ["a page is missing"] }) });
  await wrong.shell.unfinished.view();
  assert.match(wrong.shell.error, /No changes were made\. a page is missing$/);
  assert.equal(wrong.shell.unfinished.current, null);
});

test("a batch that was saved is finished without a question", async () => {
  const { shell, asked } = await started([change("save", { state: "saved" })], { resume_unfinished: () => result() });
  assert.deepEqual(asked, []);
  assert.deepEqual([shell.unfinished.current, shell.day], [null, "2026-11-23"]);
  assert.equal(shell.savedMessage, "Batch 5 was saved.");
  assert.ok(shell.overview, "the date opens");
});

test("one that a program holds a file of is told of, and View tries again", async () => {
  let held = true;
  const { shell } = await started([change("save", { state: "saved" })], {
    resume_unfinished: () => {
      if (held) throw "5-A Sepatu x2.pdf is open in another program";
      return result();
    },
  });
  assert.equal(shell.unfinished.asking, true);
  assert.match(shell.error, /open in another program/);
  held = false;
  await shell.unfinished.view();
  assert.deepEqual([shell.unfinished.current, shell.error], [null, null]);
});

test("a refusal is shown on the card, and the older dates are asked about after it", async () => {
  let held = true;
  const { shell } = await started(
    [change("undo")],
    {
      discard_unfinished: () => {
        if (held) throw "1-A Sepatu x2.pdf is open in another program";
        return [];
      },
    },
    false,
    migration,
  );
  await shell.unfinished.view();
  assert.equal(shell.error, "1-A Sepatu x2.pdf is open in another program");
  assert.equal(shell.unfinished.asking, true);
  held = false;
  await shell.unfinished.view();
  assert.equal(shell.unfinished.current, null);
  assert.ok(shell.migration);
});

test("an operation that an error left is told of at once, with no restart", async () => {
  const { shell } = await started([], { unfinished_changes: () => [change()] });
  shell.showAfterSave(["Saved, but summary.toml is open in another program."]);
  await vi.waitFor(() => assert.equal(shell.unfinished.asking, true));
});

test("Open in Read-only leaves it, and View on the line ends Read-only", async () => {
  const left = change("undo");
  const { shell, calls } = await started([left], {
    read_only: () => undefined,
    leave_read_only: () => ({ data_folder: "C:/Data", problem: null, read_only: false, unfinished: [left], migration: null }),
    resume_unfinished: () => result(),
  });
  await shell.openReadOnly();
  assert.equal(shell.unfinished.current, null);
  assert.deepEqual([access.unfinished.date, shell.day], ["2026-11-23", "2026-11-23"]);
  access.onView();
  await vi.waitFor(() => assert.equal(shell.savedMessage, "The operation was completed."));
  assert.equal(access.readOnly, false);
  assert.ok(commands(calls).indexOf("leave_read_only") < commands(calls).indexOf("resume_unfinished"));
});

test("tampering opens Check data as the date is, and Discard there checks it again", async () => {
  const left = change("save", { state: "operation_damaged" });
  const { shell, calls } = await started([left], {
    read_only: () => undefined,
    leave_read_only: () => ({ data_folder: "C:/Data", problem: null, read_only: false, unfinished: [left], migration: null }),
  });
  await shell.unfinished.check();
  assert.deepEqual([access.readOnly, shell.overlay, shell.toCheck], [true, "check-data", "2026-11-23"]);
  assert.ok(!commands(calls).includes("discard_unfinished"), "nothing is discarded before the check");
  shell.toCheck = null;
  await shell.unfinished.discardTampered();
  assert.ok(commands(calls).includes("discard_unfinished"));
  assert.deepEqual([access.readOnly, access.unfinished, shell.unfinished.tampered], [false, null, null]);
  assert.deepEqual([shell.overlay, shell.toCheck], ["check-data", "2026-11-23"]);
});
