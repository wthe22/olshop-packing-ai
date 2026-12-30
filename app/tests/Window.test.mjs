// @vitest-environment jsdom
// The whole window with an operation that did not finish (start.md, *A change that did not finish*),
// pressed through: left by **Open in Read-only**, asked again by **Resolve Error**, resumed over its date,
// its findings kept with **Save anyway**; and an error looked after once, never again and again.
//
// Run in `app/`: `npm test`.

import { afterEach, test, vi } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";
import { backend } from "./shellKit.mjs";
import { access } from "../src/lib/readOnly.svelte.ts";

const { default: Page } = await import("../src/routes/+page.svelte");

window.matchMedia ??= () => ({ matches: true, addEventListener() {}, removeEventListener() {} });

afterEach(() => {
  access.readOnly = false;
  access.unfinished = [];
});

const LEFT = {
  name: "2026-11-23_5",
  date: "2026-11-23",
  batch: 5,
  operation: "save",
  file: null,
  switched: false,
  cannot_resume: null,
  can_discard: true,
  steps: [],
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
const resumed = (errors, unfinished) => ({ errors, warnings: [], left_out: [], after_save: [], unfinished });
const press = async (name) => fireEvent.click(await screen.findByRole("button", { name }));
const count = (calls, command) => calls.filter((call) => call.command === command).length;
// Long enough for a look that starts another to run many times.
const settle = () => new Promise((done) => setTimeout(done, 100));

test("left, asked again, resumed and saved anyway, with no restart", async () => {
  const answers = [resumed(["a page is missing"], [LEFT]), resumed([], [])];
  const calls = useBackend(
    backend({
      start_info: () => info([LEFT]),
      read_only: () => null,
      leave_read_only: () => info([LEFT]),
      resume_unfinished: () => answers.shift(),
    }),
  );
  render(Page);
  await press("Open in Read-only");
  await press("Resolve Error");
  await press("Resume Operation");
  await screen.findByText("a page is missing");
  await press("Save anyway");
  await screen.findByText("The operation was completed.");
  assert.equal(screen.queryByRole("button", { name: "Resolve Error" }), null);
  assert.equal(count(calls, "resume_unfinished"), 2);
});

test("a resume's findings can be left to look at the date first", async () => {
  const calls = useBackend(
    backend({
      start_info: () => info([LEFT]),
      read_only: () => null,
      resume_unfinished: () => resumed(["a page is missing"], [LEFT]),
    }),
  );
  render(Page);
  await press("Resume Operation");
  await screen.findByText("a page is missing");
  await press("Open in Read-only");
  await screen.findByRole("button", { name: "Resolve Error" });
  assert.equal(screen.queryByText("a page is missing"), null, "the date is in view");
  assert.equal(count(calls, "discard_unfinished"), 0);
  await press("Resolve Error");
  await screen.findByRole("button", { name: "Resume Operation" });
});

test("an error is looked after once", async () => {
  const calls = useBackend(
    backend({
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
