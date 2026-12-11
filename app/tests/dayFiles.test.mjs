// A file of the date changed outside the program and **Read labels again**,
// against the faked back end: each answer reaches its command and the date is shown again; the
// read asks first and follows the `read-again-step` event in the shell's dialog.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend, emitEvent } from "./backend.mjs";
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

test("read labels again asks first and shows its steps", async () => {
  const lines = [];
  let written = true;
  const calls = useBackend({
    ...backend(),
    read_labels_again_of: () => {
      emitEvent("read-again-step", { pdf: 2, pdfs: 5, page: 3, pages: 24 });
      lines.push(shell.working);
      return written ? { written: true, errors: [] } : { written: false, errors: ["page 3 is in no output."] };
    },
  });
  const shell = new Shell();
  shell.day = "2026-10-07";
  const asked = answerQuestions(() => false);
  await shell.dateFiles.readAgain();
  assert.deepEqual(asked, [texts.day.askReadAgain]);
  assert.equal(calls.filter((call) => call.command === "read_labels_again_of").length, 0, "no read on Cancel");

  answerQuestions(() => true);
  await shell.dateFiles.readAgain();
  assert.deepEqual(lines, ["Reading labels: PDF 2 of 5, page 3 of 24"]);

  written = false;
  await shell.dateFiles.readAgain();
  assert.equal(shell.error, texts.day.readAgainFailed(["page 3 is in no output."]));
});

test("the words of a changed file, of Read labels again and of read-only mode", () => {
  const day = texts.day;
  for (const [said, want] of [
    [day.fileChanged("orders.csv", true), "orders.csv is missing"],
    [day.fileChanged("orders.csv", false), "orders.csv was changed outside the program"],
    [day.readPage(4, 7, 4, 9), "Reading labels: PDF 4 of 7, page 4 of 9"],
  ]) {
    assert.equal(said, want);
  }
  assert.match(startTexts.explain, /read-only.*nothing is written/);
});
