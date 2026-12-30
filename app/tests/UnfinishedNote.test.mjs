// @vitest-environment jsdom
// The warning while a change that did not finish waits (start.md): on every screen that opens over the
// day, naming the change; nothing while none waits.
//
// Run in `app/`: `npm test`.

import { afterEach, test } from "vitest";
import assert from "node:assert/strict";
import { createRawSnippet } from "svelte";
import { render, screen } from "@testing-library/svelte";

import Overlay from "../src/lib/Overlay.svelte";
import { access } from "../src/lib/readOnly.svelte.ts";

afterEach(() => (access.unfinished = null));

const open = () => {
  const children = createRawSnippet(() => ({ render: () => "<p>Rows</p>" }));
  render(Overlay, { title: "Search", onClose: () => {}, children });
};

test("a screen over the day names the change that waits", () => {
  access.unfinished = { date: "2026-11-23", batch: 5, operation: "save", state: "interrupted" };
  open();
  assert.ok(screen.getByText("Saving batch 5 was interrupted"));
  assert.ok(screen.getByTitle(/^Saving batch 5 of Mon,\s23\sNov\s2026 was interrupted\. View batch to check/));
  const button = screen.getByRole("button", { name: "View Batch" });
  let viewed = 0;
  access.onView = () => (viewed += 1);
  button.click();
  assert.equal(viewed, 1);
});

test("nothing is said while no change waits", () => {
  open();
  assert.ok(screen.getByText("Rows"));
  assert.equal(screen.queryByText(/was interrupted/), null);
});
