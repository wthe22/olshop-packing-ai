// @vitest-environment jsdom
// The orders found saved on the 7 dates before, on the New batch screen (duplicates.md, Check: the dates
// before): they keep the batch there until Continue, and name the file that holds them in the batch as
// it now is.

import { afterEach, test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, screen, waitFor } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";
import * as setup from "./newBatchSetup.mjs";

const { file, fileReport, found, inWindow, line, noOrderId, pageQuestion, press, readOf, removeFile, renderScreen, rowOf, texts } = setup;
const words = texts.repeats;

afterEach(cleanup);

// An order of `name`, page `page`, that yesterday's batch saved with the same label.
const before = (id, name, page) => ({
  order_id: id,
  day: "2026-10-06",
  batch: 1,
  difference: null,
  file: { path: `C:/labels/${name}`, name },
  page_start: page,
  page_end: page,
});
const tags = () => [...document.querySelectorAll(".fold .tag")].map((tag) => tag.textContent);

// Read labels of a.pdf, b.pdf and c.pdf, ticked, with the shell's part played here.
function reading(commands, props = {}) {
  const went = { planned: null, continued: 0 };
  const calls = useBackend({ discard_draft: () => null, ...commands });
  inWindow();
  const view = renderScreen({
    checkBefore: true,
    onPlan: (read) => {
      went.planned = read;
      view.rerender({ lastRead: read, draftOpen: true });
    },
    onResult: (read) => view.rerender({ lastRead: read }),
    onFiles: (files) => view.rerender({ files }),
    onContinue: () => (went.continued += 1),
    ...props,
  });
  return { went, calls };
}
const names = ["a.pdf", "b.pdf", "c.pdf"];

test("orders found saved before keep a clean read on the list, their file named, until Continue", async () => {
  const checked = readOf(names, { earlier: [before("580000000000000107", "c.pdf", 4), before("580000000000000108", "b.pdf", 1)] });
  const viewed = [];
  const { went, calls } = reading(
    { read_labels: () => readOf(names), check_earlier: () => checked, read_draft_again: () => checked },
    { onView: (file, page) => viewed.push([file.path, page]) },
  );
  await press(texts.newBatch.read);
  const fold = await screen.findByRole("button", { name: words.earlierFound(2) });
  assert.equal(went.continued, 0, "it waits for a press");
  assert.deepEqual(tags(), ["2b.pdf", "3c.pdf"], "the files that hold them, without opening the table");
  assert.equal(screen.queryByText(found.warningsHead), null, "nothing else to say");

  await fireEvent.click(fold);
  await press("p. 4");
  assert.deepEqual(viewed, [["C:/labels/c.pdf", 4]], "its pages open its file there");

  const go = screen.getByRole("button", { name: found.continue });
  assert.ok(go.classList.contains("primary"));
  await fireEvent.click(go);
  await waitFor(() => assert.equal(went.continued, 1));
  assert.deepEqual(went.planned, checked);
  assert.equal(calls.filter((call) => call.command === "check_earlier").length, 1);
});

test("× on the file that holds them leaves none, and the batch still waits for Continue", async () => {
  const checked = readOf(names, { earlier: [before("580000000000000107", "b.pdf", 2), before("580000000000000108", "c.pdf", 1)] });
  const left = [
    readOf(["b.pdf", "c.pdf"], { earlier: checked.earlier }),
    readOf(["c.pdf"], { earlier: checked.earlier.slice(1) }),
  ];
  const { went } = reading({ read_labels: () => readOf(names), check_earlier: () => checked, take_off_file: () => left.shift() });
  await press(texts.newBatch.read);
  await screen.findByRole("button", { name: words.earlierFound(2) });
  await removeFile("a.pdf");
  assert.deepEqual(tags(), ["2b.pdf", "3c.pdf"], "a file before them taken off: the list's own numbers stay");
  await removeFile("b.pdf");
  await screen.findByRole("button", { name: words.earlierFound(1) });
  assert.deepEqual(tags(), ["3c.pdf"]);
  assert.equal(went.continued, 0);
});

test("a last found order taken off says none, and going on still waits for a press", async () => {
  const checked = readOf(names, { earlier: [before("580000000000000107", "b.pdf", 2)] });
  const { went } = reading({
    read_labels: () => readOf(names),
    check_earlier: () => checked,
    take_off_file: () => readOf(["a.pdf", "c.pdf"], { earlier: [] }),
  });
  await press(texts.newBatch.read);
  await screen.findByRole("button", { name: words.earlierFound(1) });
  await removeFile("b.pdf");
  await screen.findByText(words.earlierNone);
  assert.equal(went.continued, 0);
  assert.equal(screen.getByRole("button", { name: found.continue }).disabled, false);
});

test("found after the only problem was fixed: Continue goes on, and Check after a change shows the batch as it now is", async () => {
  const problem = readOf(names, {
    earlier: [before("580000000000000107", "c.pdf", 1)],
    report: { summary: [line("no_order_id", 1)], files: [fileReport("a.pdf"), fileReport("b.pdf", [noOrderId(2)]), fileReport("c.pdf")] },
    questions: { order_ids: [pageQuestion(2)], tracking_ids: [], couriers: [] },
  });
  const without = readOf(["a.pdf", "c.pdf"], { earlier: problem.earlier });
  const { went } = reading({
    read_labels: () => readOf(names, { report: problem.report, questions: problem.questions }),
    check_earlier: () => problem,
    take_off_file: () => without,
    read_draft_again: () => without,
  });
  await press(texts.newBatch.read);
  await screen.findByRole("button", { name: words.earlierFound(1) });
  assert.ok(screen.getByRole("button", { name: found.ignore }), "a problem left keeps its words");
  await removeFile("b.pdf");
  await waitFor(() => assert.ok(screen.getByRole("button", { name: found.continue }).classList.contains("primary")));
  assert.equal(went.continued, 0);
  await press(found.continue);
  await waitFor(() => assert.equal(went.continued, 1));
});

test("nothing found, or the tick off, and a clean read goes on at once", async () => {
  const { went } = reading({ read_labels: () => readOf(["a.pdf"]), check_earlier: () => readOf(["a.pdf"], { earlier: [] }) }, { files: [file("a.pdf")] });
  await press(texts.newBatch.read);
  await waitFor(() => assert.equal(went.continued, 1));
  cleanup();
  const off = reading({ read_labels: () => readOf(["a.pdf"]) }, { files: [file("a.pdf")], checkBefore: false });
  await press(texts.newBatch.read);
  await waitFor(() => assert.equal(off.went.continued, 1));
  assert.ok(rowOf("a.pdf"));
});
