// A file of the date changed outside the program, **Check data** and **Read labels again**,
// against the faked back end: each answer reaches its command and the date is shown again; the
// read asks first and follows the `read-again-step` event in the shell's dialog.
//
// Run in `app/`: `npm test`.

import { test } from "node:test";
import assert from "node:assert/strict";

import { useBackend, emitEvent } from "./tsModule.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { answerQuestions } from "./answers.mjs";
import { texts } from "../src/texts.ts";
import { startTexts } from "../src/startTexts.ts";

test("an answer to the date's changed files reaches its command and shows the date again", async () => {
  const calls = useBackend({
    ...backend(),
    files_read_only: () => {},
    accept_files: () => {
      throw "orders.csv is missing: it cannot be accepted.";
    },
  });
  const shell = new Shell();
  shell.day = "2026-10-07";
  await shell.dateFiles.answer("read_only");
  await shell.dateFiles.answer("accept");
  const answered = calls
    .filter((call) => call.command.includes("files"))
    .map((call) => [call.command, call.args.day]);
  assert.deepEqual(answered, [
    ["files_read_only", "2026-10-07"],
    ["accept_files", "2026-10-07"],
  ]);
  assert.equal(shell.error, "orders.csv is missing: it cannot be accepted.");
  assert.equal(calls.filter((call) => call.command === "day_overview").length, 2);
});

test("check data keeps what it found for its date; read labels again asks first and shows its steps", async () => {
  const lines = [];
  let written = true;
  const calls = useBackend({
    ...backend(),
    check_date_data: () => ({
      recoverable: true,
      cells: [{ batch: 1, order_id: "580000000000000001", column: "shop" }],
    }),
    read_labels_again_of: () => {
      emitEvent("read-again-step", { kind: "batch", batch: 1, number: 1, of: 2 });
      emitEvent("read-again-step", { kind: "page", page: 3, pages: 24 });
      lines.push(shell.working);
      return written ? { written: true, errors: [] } : { written: false, errors: ["page 3 is in no output."] };
    },
  });
  const shell = new Shell();
  shell.day = "2026-10-07";
  await shell.dateFiles.check();
  assert.equal(shell.dateFiles.checked.day, "2026-10-07");
  assert.equal(shell.dateFiles.checked.data.cells[0].column, "shop");

  const asked = answerQuestions(() => false);
  await shell.dateFiles.readAgain();
  assert.deepEqual(asked, [texts.day.askReadAgain]);
  assert.equal(calls.filter((call) => call.command === "read_labels_again_of").length, 0, "no read on Cancel");

  answerQuestions(() => true);
  await shell.dateFiles.readAgain();
  assert.deepEqual(lines, [texts.day.readPage(texts.day.readBatch(1, 1, 2), 3, 24)]);
  assert.equal(shell.dateFiles.checked, null, "what Check data found is read again");

  written = false;
  await shell.dateFiles.readAgain();
  assert.equal(shell.error, texts.day.readAgainFailed(["page 3 is in no output."]));
});

test("the words of Check data and of the dates of an older Packing", () => {
  const day = texts.day;
  for (const [said, want] of [
    [day.fileChanged("orders.csv", true), "orders.csv is missing"],
    [day.fileChanged("orders.csv", false), "orders.csv was changed outside the program"],
    [day.checkedNone(true), "Every order has what its label holds."],
    [day.checkedNone(false), "No cell is empty. The label PDFs of this date are not all there."],
    [day.checkedCells(1, true), "1 empty cell the labels fill ▸"],
    [day.checkedCells(2, false), "2 empty cells, not recoverable: the label PDFs are not all there ▸"],
    [day.checkedCell("580000000000000001", 2, "shop"), "580000000000000001 · batch 2 · shop"],
    [day.readBatch(2, 1, 3), "batch 2 (1 of 3)"],
    [day.readPage("batch 2 (1 of 3)", 4, 9), "Reading labels: batch 2 (1 of 3), page 4 of 9"],
  ]) {
    assert.equal(said, want);
  }
  assert.match(startTexts.explain(1), /^1 date is in the format of v0\.8\.0-beta\.4 and older\. .* it is read-only\.$/);
  assert.match(startTexts.explain(3), /^3 dates are .* they are read-only\.$/);
});
