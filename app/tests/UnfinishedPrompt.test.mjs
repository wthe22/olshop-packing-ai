// @vitest-environment jsdom
// The start's question about a change that did not finish, drawn and pressed (start.md, *A change
// that did not finish*): what it was doing in the title, where it stopped in a line, *Details*
// closed at first with its folder and steps, **Resume** and **Discard** handed to the shell, and
// the check's findings of a resume with *Save anyway* for a save only.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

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
  cannot_discard: null,
  steps: ["2026-11-23 07:23:00 started save", "2026-11-23 07:23:01 records_written"],
  ...overrides,
});

function draw(props = {}) {
  const pressed = [];
  render(UnfinishedPrompt, {
    version: "v0.10.0-alpha.3",
    change: change(),
    more: 0,
    busy: false,
    progress: null,
    findings: null,
    error: null,
    onResume: () => pressed.push("resume"),
    onSaveAnyway: () => pressed.push("saveAnyway"),
    onDiscard: () => pressed.push("discard"),
    onSkip: () => pressed.push("skip"),
    ...props,
  });
  return pressed;
}

const button = (name) => screen.queryByRole("button", { name });

test("it names what was doing and where it stopped, the details closed", () => {
  draw();
  const day = formatDay("2026-11-23");
  assert.ok(screen.getByText(`Saving batch 5 of ${day} did not finish`));
  assert.ok(screen.getByText(words.before));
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
  assert.deepEqual(pressed, ["resume", "discard"]);
  draw({ busy: true, progress: "Checking" });
  assert.ok(screen.getAllByRole("button", { name: words.resume }).at(-1).disabled);
  assert.ok(screen.getByText("Checking"));
});

test("after the switch it says Discard puts the date back", () => {
  draw({ change: change({ switched: true }) });
  assert.ok(screen.getByText(words.after));
});

test("a change it cannot resume says why and offers Discard only", () => {
  draw({ change: change({ operation: null, cannot_resume: "its record is damaged" }) });
  assert.ok(screen.getByText(words.cannotResume("its record is damaged")));
  assert.equal(button(words.resume), null);
  assert.ok(button(words.discard));
  assert.ok(screen.getByText(words.title(words.what(null, formatDay("2026-11-23"), 5, null))));
});

test("a change it can neither resume nor discard is passed with Skip", async () => {
  const pressed = draw({
    change: change({ cannot_resume: "a file is gone", cannot_discard: "a copy is damaged" }),
  });
  assert.ok(screen.getByText(words.neither));
  assert.equal(button(words.discard), null);
  await fireEvent.click(button(words.skip));
  assert.deepEqual(pressed, ["skip"]);
});

test("a save's findings offer Save anyway; another change's only Discard", async () => {
  const findings = { errors: ["a page is missing"], warnings: ["the pages are in another order"] };
  const pressed = draw({ findings, more: 1 });
  assert.ok(screen.getByText(words.findings));
  assert.ok(screen.getByText("a page is missing"));
  assert.ok(screen.getByText(words.more(1)));
  assert.equal(button(words.resume), null);
  await fireEvent.click(button(words.saveAnyway));
  assert.deepEqual(pressed, ["saveAnyway"]);
  document.body.innerHTML = "";
  draw({ findings, change: change({ operation: "reprint", file: "Reprint 2 x3.pdf", batch: null }) });
  assert.equal(button(words.saveAnyway), null);
  assert.ok(button(words.discard));
});

test("each change reads in words of its own", () => {
  const day = "Mon, 23 Nov 2026";
  const said = ["save", "amend", "undo", "reprint", "make_again", "mark", "read_again", "fix", "migrate"].map(
    (operation) => words.what(operation, day, 5, "Reprint 2 x3.pdf"),
  );
  assert.equal(new Set(said).size, said.length);
  assert.ok(said.every((line) => line.includes(day)));
  assert.equal(words.what("make_again", day, null, null), `Making a PDF of ${day} again`);
  assert.match(words.leftOut(1), /^1 PDF could not/);
  assert.match(words.leftOut(2), /^2 PDFs could not/);
  assert.match(words.more(2), /^2 more changes/);
});
