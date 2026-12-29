// The shell with changes that did not finish (start.md, *A change that did not finish*), with a
// faked back end: nothing opens before the answer, **Resume Operation** and **Discard** are sent for the
// first change, a resume's findings wait for *Save anyway* or *Discard*, and the start goes on —
// to the older dates' question, or the day — once none is left.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend, emitEvent } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { access } from "../src/lib/readOnly.svelte.ts";

const change = (name, operation = "save") => ({
  name,
  date: "2026-11-23",
  batch: 5,
  operation,
  file: null,
  switched: false,
  cannot_resume: null,
  cannot_discard: null,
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
  const calls = useBackend(
    backend({
      start_info: () => info([change("2026-11-23_5")]),
      resume_unfinished: (args) => {
        emitEvent("resume-progress", { stage: "Verifying", page: 0, pages: 1 });
        steps = shell.unfinished.progress;
        return result({ left_out: ["5-A Sepatu x2.pdf"] });
      },
    }),
  );
  const shell = new Shell();
  await shell.load();
  await shell.unfinished.resume();
  const sent = calls.find((call) => call.command === "resume_unfinished");
  assert.deepEqual(sent.args, { name: "2026-11-23_5", saveAnyway: false });
  assert.ok(steps, "the step shows while it runs");
  assert.equal(shell.unfinished.current, null);
  assert.ok(commands(calls).includes("panel_dates"), "the day opens");
  assert.match(shell.error, /^1 PDF could not be checked/);
  assert.equal(shell.unfinished.busy, false);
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
  assert.equal(shell.unfinished.more, 1);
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

test("a change that can be neither resumed nor discarded is passed for this run", async () => {
  const stuck = { ...change("2026-11-23_5"), cannot_resume: "gone", cannot_discard: "damaged" };
  const calls = useBackend(backend({ start_info: () => info([stuck]) }));
  const shell = new Shell();
  await shell.load();
  await shell.unfinished.skip();
  assert.equal(shell.unfinished.current, null);
  assert.ok(commands(calls).includes("panel_dates"));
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
  assert.ok(commands(calls).includes("panel_dates"), "the day opens");
  assert.ok(!commands(calls).some((name) => /_unfinished$/.test(name)), "neither resumed nor discarded");
});
