// A file of the date changed outside the program or missing, against the faked back end: the
// answer reaches its command and the date is shown again.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";
import { texts } from "../src/texts.ts";
import { startTexts } from "../src/startTexts.ts";

test("an answer to the date's changed files reaches its command and shows the date again", async () => {
  const calls = useBackend({
    ...backend(),
    files_read_only: () => {},
  });
  const shell = new Shell();
  shell.day = "2026-10-07";
  await shell.dateFiles.answer("read_only");
  const answered = calls
    .filter((call) => call.command.includes("files"))
    .map((call) => [call.command, call.args.day]);
  assert.deepEqual(answered, [["files_read_only", "2026-10-07"]]);
  assert.equal(calls.filter((call) => call.command === "day_overview").length, 1);
});

test("the words of a changed or missing file and of read-only mode", () => {
  const day = texts.day;
  for (const [said, want] of [
    [day.fileChanged("label-pages.csv", true), "label-pages.csv is missing"],
    [day.fileChanged("label-pages.csv", false), "label-pages.csv was changed outside the app: it is used as it is"],
    [day.filesRefused, "Nothing of this date can be saved until the missing file is back."],
  ]) {
    assert.equal(said, want);
  }
  assert.match(startTexts.explain, /Read-only.*without changing it/);
});
