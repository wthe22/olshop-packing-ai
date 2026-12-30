// @vitest-environment jsdom
// The start's question about a change that did not finish, drawn and pressed (start.md, *A change
// that did not finish*): what it was doing in the title, where it stopped in a line, *Details*
// closed at first with its folder and steps, **Resume Operation** and **Discard** handed to the shell, and
// what to do in each state the date can be in.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";

const { default: UnfinishedPrompt } = await import("../src/lib/UnfinishedPrompt.svelte");
const { startTexts } = await import("../src/startTexts.ts");
const { formatDay } = await import("../src/dates.ts");

const words = startTexts.unfinished;

const change = (overrides = {}) => ({
  name: "2026-11-23_5",
  date: "2026-11-23",
  batch: 5,
  operation: "save",
  file: null,
  switched: false,
  cannot_resume: null,
  can_discard: true,
  steps: ["2026-11-23 07:23:00 started save", "2026-11-23 07:23:01 records_written"],
  ...overrides,
});

function draw(props = {}) {
  const pressed = [];
  render(UnfinishedPrompt, {
    version: "v0.10.0-alpha.3",
    change: change(),
    busy: false,
    error: null,
    onResume: () => pressed.push("resume"),
    onDiscard: () => pressed.push("discard"),
    onReadOnly: () => pressed.push("readOnly"),
    ...props,
  });
  return pressed;
}

const button = (name) => screen.queryByRole("button", { name });

test("it names what was doing and where it stopped, the details closed", () => {
  draw();
  const day = formatDay("2026-11-23");
  assert.ok(screen.getByText("Unsaved changes due to an error"));
  assert.ok(screen.getByText(`Unexpected error occurred while saving batch 5 of ${day}.`));
  assert.ok(screen.getByText(words.partly));
  assert.ok(screen.getByText(words.either));
  const details = button(words.details);
  assert.equal(details.getAttribute("aria-expanded"), "false");
  assert.equal(screen.queryByText("working\\2026-11-23_5"), null);
});

test("Details shows its folder and the steps it got through", async () => {
  draw();
  await fireEvent.click(button(words.details));
  assert.ok(screen.getByText("working\\2026-11-23_5"));
  assert.ok(screen.getByText("2026-11-23 07:23:00 started save"));
});

test("Resume and Discard are handed to the shell, and wait while it works", async () => {
  const pressed = draw();
  await fireEvent.click(button(words.resume));
  await fireEvent.click(button(words.discard));
  await fireEvent.click(button(words.readOnly));
  assert.deepEqual(pressed, ["resume", "discard", "readOnly"]);
  draw({ busy: true });
  assert.ok(screen.getAllByRole("button", { name: words.resume }).at(-1).disabled);
});

const names = () => screen.getAllByRole("button").map((one) => one.textContent.trim()).slice(1);

test("one that stopped before it changed anything says so, with no warning", () => {
  draw({ change: change({ operation: null, cannot_resume: "nothing_changed" }) });
  assert.ok(screen.getByText(words.nothingChanged));
  assert.equal(screen.queryByText(words.partly), null);
  assert.equal(screen.queryByText(words.tampered), null);
  assert.deepEqual(names(), [words.discard, words.readOnly]);
});

test("what Packing cannot cause is warned as tampering, with what can still be done", () => {
  const cases = [
    [{ cannot_resume: "operation_damaged" }, words.operationDamaged, [words.discard, words.readOnly]],
    [{ cannot_resume: "date_changed" }, words.dateChanged, [words.readOnly, words.discardAndCheck]],
    [{ can_discard: false }, words.onlyResume, [words.readOnly, words.resume]],
    [{ can_discard: false, cannot_resume: "operation_damaged" }, words.onlyView, [words.readOnly]],
  ];
  for (const [state, guide, buttons] of cases) {
    draw({ change: change(state) });
    assert.ok(screen.getByText(words.tampered));
    assert.ok(screen.getByText(guide));
    assert.deepEqual(names(), buttons);
    cleanup();
  }
});

test("each change reads in words of its own", () => {
  const day = "Mon, 23 Nov 2026";
  const said = ["save", "amend", "undo", "make_again", "mark", "fix", "migrate"].map((operation) =>
    words.what(operation, day, 5, "1-A Sepatu x2.pdf"),
  );
  assert.equal(new Set(said).size, said.length);
  assert.ok(said.every((line) => line.includes(day)));
});
