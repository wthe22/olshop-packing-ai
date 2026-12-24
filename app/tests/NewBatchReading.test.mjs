// @vitest-environment jsdom
// New batch while labels are read (new-batch.md): a PDF added meanwhile is not in the batch, and leaving the
// screen stops the read.
//
// Run in `app/`: `npm test`.

import { screen, waitFor } from "@testing-library/svelte";
import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { file, inWindow, press, readOf, renderScreen, statusOf } from "./newBatchSetup.mjs";

const { texts } = await import("../src/texts.ts");
const found = texts.findings;

test("a PDF added while the others are read keeps the batch on the list: it is not in it", async () => {
  let finish;
  useBackend({
    "plugin:dialog|open": () => ["C:/labels/late.pdf"],
    check_files: () => [file("late.pdf")],
    read_labels: () => new Promise((resolve) => (finish = resolve)),
    discard_draft: () => null,
  });
  inWindow();
  const view = renderScreen({
    files: [file("a.pdf")],
    onFiles: (files) => view.rerender({ files }),
    onPlan: (read) => view.rerender({ lastRead: read, draftOpen: true }),
  });
  await press(texts.newBatch.read);
  await waitFor(() => assert.ok(finish));
  view.rerender({ files: [file("a.pdf"), file("late.pdf")] });
  finish(readOf(["a.pdf"]));
  await screen.findByRole("button", { name: found.continue });
  assert.equal(screen.getByRole("button", { name: found.continue }).disabled, true, "late.pdf is read first");
  assert.equal(statusOf("late.pdf"), found.notRead);
});

test("the screen left while it reads stops the read, and a read that ends all the same is let go", async () => {
  let finish;
  const calls = useBackend({
    read_labels: () => new Promise((resolve) => (finish = resolve)),
    cancel_read: () => null,
    discard_draft: () => null,
  });
  inWindow();
  const view = renderScreen({ files: [file("a.pdf")] });
  await press(texts.newBatch.read);
  await waitFor(() => assert.ok(finish));
  view.unmount();
  finish(readOf(["a.pdf"]));
  const after = () => calls.map(({ command }) => command).filter((name) => /cancel_read|discard_draft/.test(name));
  await waitFor(() => assert.deepEqual(after(), ["discard_draft", "cancel_read", "discard_draft"]));
});
