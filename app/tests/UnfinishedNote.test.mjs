// @vitest-environment jsdom
// The warning while a change that did not finish waits (start.md): on every screen that opens over the
// day, naming the date; nothing while none waits.
//
// Run in `app/`: `npm test`.

import { afterEach, test } from "vitest";
import assert from "node:assert/strict";
import { createRawSnippet } from "svelte";
import { render, screen } from "@testing-library/svelte";

import Overlay from "../src/lib/Overlay.svelte";
import { access } from "../src/lib/readOnly.svelte.ts";

afterEach(() => (access.unfinished = []));

const open = () => {
  const children = createRawSnippet(() => ({ render: () => "<p>Rows</p>" }));
  render(Overlay, { title: "Search", onClose: () => {}, children });
};

test("a screen over the day names the date whose change waits", () => {
  access.unfinished = ["2026-11-23"];
  open();
  assert.ok(screen.getByText(/^Data of Mon, 23 Nov 2026 may be incomplete or inconsistent/));
  screen.getByRole("button", { name: "Resolve Error" }).click();
  assert.deepEqual(access.unfinished, [], "the change is asked about again");
});

test("nothing is said while no change waits", () => {
  open();
  assert.ok(screen.getByText("Rows"));
  assert.equal(screen.queryByText(/may be incomplete/), null);
});
