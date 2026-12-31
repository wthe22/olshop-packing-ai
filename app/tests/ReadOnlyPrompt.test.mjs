// @vitest-environment jsdom
// The start's card of a data folder that cannot be opened as usual (start.md, *A data folder that does
// not open*): why, and **Open in Read-only**; for one that is not there **Choose another folder** alone,
// as there is no data to view.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";

const { default: ReadOnlyPrompt } = await import("../src/lib/ReadOnlyPrompt.svelte");
const { startTexts } = await import("../src/startTexts.ts");
const { texts } = await import("../src/texts.ts");

function draw(props) {
  const pressed = [];
  render(ReadOnlyPrompt, {
    version: "v0.13.0",
    busy: false,
    error: null,
    onOpen: () => pressed.push("read-only"),
    onChoose: () => pressed.push("choose"),
    ...props,
  });
  return pressed;
}

const buttons = () => screen.getAllByRole("button").map((button) => button.textContent.trim());

test("data that cannot be read is offered in Read-only", async () => {
  const pressed = draw({ problem: "config.toml, line 3, column 1: expected a table name", folderMissing: false });
  assert.ok(screen.getByText("config.toml, line 3, column 1: expected a table name"));
  assert.ok(screen.getByText(startTexts.explain));
  assert.deepEqual(buttons(), [startTexts.readOnly]);
  await fireEvent.click(screen.getByRole("button"));
  assert.deepEqual(pressed, ["read-only"]);
  cleanup();
});

test("a folder that is not there offers another folder, and no view of data that is not there", async () => {
  const pressed = draw({ problem: "D:\\Data was not found.", folderMissing: true, error: "It could not be opened." });
  assert.equal(screen.queryByText(startTexts.explain), null);
  assert.ok(screen.getByText("It could not be opened."), "a folder that failed says why");
  assert.deepEqual(buttons(), [texts.start.chooseFolder]);
  await fireEvent.click(screen.getByRole("button"));
  assert.deepEqual(pressed, ["choose"]);
  cleanup();
});
