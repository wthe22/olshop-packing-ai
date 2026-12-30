// The shell with changes that did not finish (start.md, *A change that did not finish*), with a
// faked back end: nothing opens before the answer, **Resume Operation** and **Discard** are sent for the
// first change, a resume's findings wait for *Save anyway* or *Discard*, and the start goes on —
// to the older dates' question, or the day — once none is left.
//
// Run in `app/`: `npm test`.

import { afterEach, test, vi } from "vitest";
import assert from "node:assert/strict";

import { useBackend, emitEvent } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { access } from "../src/lib/readOnly.svelte.ts";

afterEach(() => {
  access.readOnly = false;
  access.unfinished = [];
});

const change = (name, operation = "save") => ({
  name,
  date: "2026-11-23",
  batch: 5,
  operation,
  file: null,
  switched: false,
  cannot_resume: null,
  can_discard: true,
  steps: [],
});

const info = (unfinished, migration = null) => ({
  today: "2026-11-23",
  exe_dir: "",
  data_folder: "C:/Data",
  version: "0.1",
  problem: null,
  read_only: false,
  unfinished,
  migration,
});

const result = (overrides = {}) => ({
  errors: [],
  warnings: [],
  left_out: [],
  left_out_pages: [],
  inputs_missing: [],
  inputs_changed: [],
  after_save: [],
  unfinished: [],
  ...overrides,
});

const commands = (calls) => calls.map((call) => call.command);

test("a change that did not finish is asked about before anything opens", async () => {
  const calls = useBackend(backend({ start_info: () => info([change("2026-11-23_5")]) }));
  const shell = new Shell();
  await shell.load();
  assert.equal(shell.unfinished.current.name, "2026-11-23_5");
  assert.deepEqual(commands(calls), ["start_info"], "nothing is read or written before the answer");
});

test("Resume sends the change and opens the day once none is left", async () => {
  let steps = null;
  let asking = null;
  const calls = useBackend(
    backend({
      start_info: () => info([change("2026-11-23_5")]),
      resume_unfinished: (args) => {
        emitEvent("resume-progress", { stage: "Verifying", page: 0, pages: 1 });
        steps = shell.unfinished.progress;
        asking = shell.unfinished.asking;
        return result({ left_out: ["5-A Sepatu x2.pdf"] });
      },
    }),
  );
  const shell = new Shell();
  await shell.load();
  await shell.unfinished.resume();
  const sent = calls.find((call) => call.command === "resume_unfinished");
  assert.deepEqual(sent.args, { name: "2026-11-23_5", saveAnyway: false });
  assert.equal(steps.stage, "Verifying", "the step shows while it runs");
  assert.equal(asking, false, "over the screen of its date, not the card");
  assert.equal(shell.day, "2026-11-23");
  assert.equal(shell.unfinished.current, null);
  assert.ok(commands(calls).includes("panel_dates"), "the day opens");
  assert.match(shell.error, /^1 PDF could not be checked/);
  assert.equal(shell.unfinished.busy, false);
  assert.equal(shell.savedMessage, "The operation was completed.");
});

test("a resume's findings wait; Save anyway sends it again, and Discard takes it away", async () => {
  let answers = [result({ errors: ["a page is missing"] }), result()];
  const calls = useBackend(
    backend({
      start_info: () => info([change("2026-11-23_5"), change("2026-11-23_6", "undo")]),
      resume_unfinished: () => answers.shift(),
      discard_unfinished: () => [],
    }),
  );
  const shell = new Shell();
  await shell.load();
  await shell.unfinished.resume();
  assert.deepEqual(shell.unfinished.findings.errors, ["a page is missing"]);
  assert.equal(shell.unfinished.asking, false, "shown over the date, as after a save");
  assert.equal(shell.unfinished.mayKeep, true);
  assert.ok(!commands(calls).includes("panel_dates"));
  await shell.unfinished.resume(true);
  const resumes = calls.filter((call) => call.command === "resume_unfinished");
  assert.equal(resumes.at(-1).args.saveAnyway, true);
  assert.equal(shell.unfinished.current, null, "the back end named none left");

  answers = [];
  useBackend(
    backend({
      start_info: () => info([change("2026-11-23_6", "undo")]),
      discard_unfinished: (args) => {
        assert.deepEqual(args, { name: "2026-11-23_6" });
        return [];
      },
    }),
  );
  const again = new Shell();
  await again.load();
  await again.unfinished.discard();
  assert.equal(again.unfinished.current, null);
});

test("the older dates are asked about after the changes, and a refusal is shown", async () => {
  const migration = { to: "3.1", files: [{ date: "2026-10-07", schema: "3.0", reason: null }] };
  const calls = useBackend(
    backend({
      start_info: () => info([change("2026-11-23_5")], migration),
      discard_unfinished: () => {
        throw "1-A Sepatu x2.pdf is open in another program";
      },
    }),
  );
  const shell = new Shell();
  await shell.load();
  await shell.unfinished.discard();
  assert.equal(shell.error, "1-A Sepatu x2.pdf is open in another program");
  assert.ok(shell.unfinished.current, "still asked");
  useBackend(backend({ start_info: () => info([change("2026-11-23_5")], migration), discard_unfinished: () => [] }));
  await shell.unfinished.discard();
  assert.equal(shell.unfinished.current, null);
  assert.ok(shell.migration, "then the older dates");
  assert.ok(!commands(calls).includes("panel_dates"));
});

test("a date changed outside Packing opens Check data once discarded; so does a resumed Fix", async () => {
  const outside = { ...change("2026-11-23_5"), cannot_resume: "date_changed" };
  useBackend(backend({ start_info: () => info([outside]), discard_unfinished: () => [] }));
  const shell = new Shell();
  await shell.load();
  await shell.unfinished.discard();
  assert.deepEqual([shell.overlay, shell.toCheck], ["check-data", "2026-11-23"]);

  useBackend(backend({ start_info: () => info([change("2026-11-23", "fix")]), resume_unfinished: () => result() }));
  const again = new Shell();
  await again.load();
  await again.unfinished.resume();
  assert.deepEqual([again.overlay, again.toCheck], ["check-data", "2026-11-23"]);
});

test("a save that could not finish is asked about at once, with no restart", async () => {
  const left = change("2026-11-23_5");
  useBackend(backend({ start_info: () => info([]), unfinished_changes: () => [left] }));
  const shell = new Shell();
  await shell.load();
  shell.showAfterSave(["Saved, but summary.toml is open in another program."]);
  await vi.waitFor(() => assert.equal(shell.unfinished.current?.name, left.name));
  assert.equal(shell.unfinished.asking, true);
});

test("Resolve Error asks again, and the answer ends Read-only", async () => {
  const migration = { to: "3.1", files: [{ date: "2026-10-07", schema: "3.0", reason: null }] };
  const left = change("2026-11-23_5");
  const calls = useBackend(
    backend({
      start_info: () => info([left]),
      read_only: () => undefined,
      leave_read_only: () => ({ data_folder: "C:/Data", problem: null, read_only: false, unfinished: [left], migration }),
      resume_unfinished: () => result(),
    }),
  );
  const shell = new Shell();
  await shell.load();
  await shell.openReadOnly();
  await shell.unfinished.resume();
  assert.ok(!commands(calls).includes("leave_read_only"), "nothing while it is left");
  access.unfinished = [];
  assert.equal(shell.unfinished.asking, true);
  await shell.unfinished.resume();
  assert.equal(access.readOnly, false);
  assert.ok(commands(calls).indexOf("leave_read_only") < commands(calls).indexOf("resume_unfinished"));
  assert.ok(shell.migration, "the older dates are asked about after it, as at start");
});

test("Open in Read-only leaves the change as it is and opens the dates, older ones too", async () => {
  const migration = { to: "3.1", files: [{ date: "2026-10-07", schema: "3.0", reason: null }] };
  const calls = useBackend(
    backend({ start_info: () => info([change("2026-11-23_5")], migration), read_only: () => undefined }),
  );
  const shell = new Shell();
  await shell.load();
  await shell.openReadOnly();
  assert.equal(shell.unfinished.current, null);
  assert.equal(shell.migration, null);
  assert.deepEqual(access.unfinished, ["2026-11-23"], "its date is warned about on every screen");
  assert.equal(shell.day, "2026-11-23", "and opens");
  assert.ok(commands(calls).includes("panel_dates"), "the day opens");
  assert.ok(!commands(calls).some((name) => /_unfinished$/.test(name)), "neither resumed nor discarded");
});
