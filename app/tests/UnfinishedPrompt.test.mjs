// @vitest-environment jsdom
// The card of a change that did not finish, drawn and pressed (start.md, *A change that did not finish*):
// what each state says and the buttons it has.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";

const { default: UnfinishedPrompt } = await import("../src/lib/UnfinishedPrompt.svelte");
const { doing, startTexts } = await import("../src/startTexts.ts");

const change = (more = {}) => ({
  name: "2026-11-23_5",
  date: "2026-11-23",
  batch: 5,
  operation: "save",
  file: null,
  state: "interrupted",
  can_discard: true,
  ...more,
});

function draw(props = {}) {
  const pressed = [];
  render(UnfinishedPrompt, {
    version: "v0.1",
    change: change(),
    busy: false,
    error: null,
    onView: () => pressed.push("view"),
    onDismiss: () => pressed.push("ok"),
    onCheck: () => pressed.push("check"),
    onReadOnly: () => pressed.push("readOnly"),
    ...props,
  });
  return pressed;
}

const said = [
  [{}, "An unexpected error occurred", /^Saving batch 5 of Mon, 23 Nov 2026 was interrupted\. View batch to check and complete the operation\.$/, ["readOnly", "view"]],
  [{ operation: "fix", batch: null }, "An unexpected error occurred", /^Fixing the data of Mon, 23 Nov 2026 was interrupted\. Open Check data to complete the operation\.$/, ["readOnly", "view"]],
  [{ operation: "migrate", batch: null }, "An unexpected error occurred", /^Migrating the data of Mon, 23 Nov 2026 was interrupted\. Continue to complete the operation\.$/, ["readOnly", "view"]],
  [{ state: "nothing_changed" }, "An unexpected error occurred", /was not saved\. No changes were made\. Please save the batch again\.$/, ["ok"]],
  [{ state: "nothing_changed", operation: "undo" }, "An unexpected error occurred", /^Reverting batch 5 .* Please try again\.$/, ["ok"]],
  [{ state: "operation_damaged" }, "Data tampering or disk corruption was detected", /^Check data of Mon, 23 Nov 2026 to find the problem\.$/, ["readOnly", "check"]],
];

test("each state says what happened and has its buttons", async () => {
  for (const [state, title, line, answers] of said) {
    const pressed = draw({ change: change(state) });
    assert.ok(screen.getByText(title));
    assert.ok(screen.getByText(line));
    for (const button of screen.getAllByRole("button")) await fireEvent.click(button);
    assert.deepEqual(pressed, answers);
    cleanup();
  }
});

test("the buttons wait while it works, and a refusal is shown", () => {
  draw({ busy: true, error: "a file is open in another program" });
  assert.ok(screen.getAllByRole("button").every((button) => button.disabled));
  assert.ok(screen.getByText("a file is open in another program"));
});

test("the button names what it opens", () => {
  for (const [more, name] of [
    [{}, "View Batch"],
    [{ operation: "mark", batch: null }, "View Date"],
    [{ operation: "fix", batch: null }, "Check Data"],
    [{ operation: "migrate", batch: null }, "Continue"],
  ]) {
    draw({ change: change(more) });
    assert.ok(screen.getByRole("button", { name }));
    cleanup();
  }
});

test("Check data says why it cannot be tried again", () => {
  const why = (more) => startTexts.unfinished.askDiscard(change(more)).split("interrupted, and ")[1];
  assert.equal(why({ state: "operation_damaged" }), "the operation data is incomplete or corrupted.");
  assert.equal(why({ state: "date_changed" }), "data was changed outside the app.");
  assert.equal(why({ state: "operation_damaged", can_discard: false }), "both the operation data and the backup are corrupted.");
});

test("each operation reads in words of its own", () => {
  const kinds = ["save", "amend", "undo", "make_again", "mark", "fix", "migrate", null];
  assert.equal(new Set(kinds.map((operation) => doing(change({ operation })))).size, kinds.length);
});
