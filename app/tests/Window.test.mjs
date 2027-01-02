// @vitest-environment jsdom
// The whole window with an operation that did not finish (start.md, *A change that did not finish*),
// pressed through: left by **Open in Read-only**, viewed on its Sort screen, saved again with a finding kept
// by **Save anyway**; a tampered one discarded on Check data; and an error looked after once. And the marks of a
// group PDF, drawn again as they are written.
//
// Run in `app/`: `npm test`.

import { afterEach, test, vi } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";
import { batchView, dayOverview, groupPdf } from "./fixtures.ts";
import { backend, read } from "./shellKit.mjs";
import { confirmBox } from "../src/lib/confirm.svelte.ts";
import { access } from "../src/lib/readOnly.svelte.ts";
import { texts } from "../src/texts.ts";

const { default: Page } = await import("../src/routes/+page.svelte");

// The window asks its questions itself here: the shell tests' answer is taken off again.
const { ask, choose } = confirmBox;
const asking = (extra) => {
  const commands = backend(extra);
  Object.assign(confirmBox, { ask, choose });
  return commands;
};

window.matchMedia ??= () => ({ matches: true, addEventListener() {}, removeEventListener() {} });

afterEach(() => {
  access.readOnly = false;
  access.unfinished = null;
});

const LEFT = {
  name: "2026-11-23_5",
  date: "2026-11-23",
  batch: 5,
  operation: "save",
  file: null,
  state: "interrupted",
  can_discard: true,
};
const info = (unfinished) => ({
  today: "2026-11-24",
  exe_dir: "",
  data_folder: "C:/Data",
  version: "v0.1",
  problem: null,
  read_only: false,
  theme: "dark",
  unfinished,
  migration: null,
});
const press = async (name) => fireEvent.click(await screen.findByRole("button", { name }));
const count = (calls, command) => calls.filter((call) => call.command === command).length;
// Long enough for a look that starts another to run many times.
const settle = () => new Promise((done) => setTimeout(done, 100));

test("left, viewed, tried again and saved anyway, with no restart", async () => {
  const saved = (more) => ({ batch: 5, pdfs: 1, saved: true, errors: [], warnings: [], after_save: [], ...more });
  const answers = [saved({ saved: false, errors: ["a page is missing"] }), saved()];
  const calls = useBackend(
    asking({
      start_info: () => info([LEFT]),
      read_only: () => null,
      leave_read_only: () => info([LEFT]),
      view_interrupted: () => ({ batch: 5, files: [], read: read() }),
      discard_unfinished: () => [],
      save_batch: () => answers.shift(),
    }),
  );
  render(Page);
  await press("Open in Read-only");
  await press("View Batch");
  await screen.findByText("Try again?");
  assert.equal(count(calls, "discard_unfinished"), 0, "nothing goes before the answer");
  await press("Yes");
  await screen.findByText("a page is missing");
  await press("Save anyway");
  await vi.waitFor(() => assert.equal(count(calls, "save_batch"), 2));
  await screen.findByText(/^Batch 5 saved|Batch 5 was saved/);
  assert.equal(count(calls, "discard_unfinished"), 1);
});

test("a tampered date is checked first, and its page asks to discard", async () => {
  const left = { ...LEFT, state: "date_changed" };
  const calls = useBackend(
    asking({
      start_info: () => info([left]),
      read_only: () => null,
      leave_read_only: () => info([left]),
      panel_dates: () => ({ dates: [{ date: "2026-11-23", folder: "C:/Data/2026-11-23" }] }),
      check_date: () => ({ kind: "changed", files: ["label-pages.csv"], problems: [], old_format: null }),
      cancel_check: () => null,
      discard_unfinished: () => [],
    }),
  );
  render(Page);
  await press("Check Data");
  await screen.findByText(/^Changed outside the app: label-pages\.csv\./);
  assert.equal(count(calls, "discard_unfinished"), 0);
  assert.equal(screen.queryByText(/Open this date/), null, "the page asks itself");
  assert.ok(screen.getByText(/was interrupted, and data was changed outside the app\.$/));
  assert.ok(screen.getByText("Discard will cancel this operation. Batch 5 will not be saved."));
  await press("Discard");
  await vi.waitFor(() => assert.equal(count(calls, "check_date"), 2, "checked again"));
  assert.equal(screen.queryByRole("button", { name: "Discard" }), null);
  await screen.findByText(/Open this date/);
  assert.equal(count(calls, "discard_unfinished"), 1);
});

test("an error is looked after once", async () => {
  const calls = useBackend(
    asking({
      start_info: () => info([]),
      day_overview: () => {
        throw "The date cannot be read";
      },
    }),
  );
  render(Page);
  await vi.waitFor(() => assert.ok(count(calls, "unfinished_changes") > 0));
  await settle();
  assert.equal(count(calls, "unfinished_changes"), 1);
});

test("the Printed tick takes Sent off its row at once, and so does Sent's ✕", async () => {
  const pdfs = [groupPdf("A", { file: "1-A.pdf", sent: "10:42" }), groupPdf("B", { file: "1-B.pdf", sent: "11:42" })];
  const calls = useBackend(
    asking({
      start_info: () => info([]),
      day_overview: () => dayOverview([batchView(1, { pdfs })], { day: "2026-11-24" }),
      set_printed: () => [],
      set_sent: () => [],
    }),
  );
  render(Page);
  const box = await screen.findByLabelText(texts.day.printedLabel("1-A.pdf"));
  const sent = () => screen.queryAllByText(/^Sent 1/).map((mark) => mark.textContent.trim());
  assert.deepEqual(sent(), ["Sent 10:42", "Sent 11:42"]);
  assert.equal(box.title, texts.day.mark, "what a press does");
  await fireEvent.click(box);
  await vi.waitFor(() => assert.deepEqual([box.checked, sent()], [true, ["Sent 11:42"]]));
  assert.equal(box.title, texts.day.unmark);
  await fireEvent.click(box);
  await vi.waitFor(() => assert.deepEqual([box.checked, sent()], [false, ["Sent 10:42", "Sent 11:42"]]));
  await fireEvent.click(screen.getByLabelText(texts.day.unsendLabel("1-B.pdf")));
  await vi.waitFor(() => assert.deepEqual(sent(), ["Sent 10:42"]));
  assert.deepEqual([count(calls, "set_printed"), count(calls, "set_sent")], [2, 1]);
});
