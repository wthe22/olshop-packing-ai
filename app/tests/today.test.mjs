// Today while the program stays open past midnight: the new day is today, the open date stays and is asked
// about before a new batch.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { answerQuestions } from "./answers.mjs";
import { Shell, backend } from "./shellKit.mjs";

const { lookAtToday, pcDate } = await import("../src/lib/today.ts");

test("the PC's date is its own, not the one at Greenwich", () => {
  assert.equal(pcDate(new Date(2026, 0, 5, 0, 1)), "2026-01-05");
  assert.equal(pcDate(new Date(2026, 11, 31, 23, 59)), "2026-12-31");
});

test("past midnight the open date is no longer today, and a new batch asks", async () => {
  const started = "2026-10-07";
  const start_info = () => ({
    today: started,
    exe_dir: "C:/Packing",
    data_folder: "C:/Data",
    version: "0.12",
    problem: null,
    read_only: false,
  });
  const calls = useBackend(backend({ start_info }));
  const shell = new Shell();
  await shell.load();
  const panels = () => calls.filter(({ command }) => command === "panel_dates").length;
  const read = panels();

  await lookAtToday(shell, new Date(2026, 9, 7, 23, 59));
  assert.deepEqual([shell.today, panels()], [started, read], "the same day: nothing is read");

  await lookAtToday(shell, new Date(2026, 9, 8, 0, 0));
  assert.equal(shell.today, "2026-10-08");
  assert.equal(shell.day, started, "the open date stays");
  assert.equal(panels(), read + 1, "the panel lists the new day");

  const asked = answerQuestions(() => false);
  await shell.startBatch();
  assert.deepEqual([asked.length, asked[0].warning, shell.screen], [1, true, "day"]);
});
