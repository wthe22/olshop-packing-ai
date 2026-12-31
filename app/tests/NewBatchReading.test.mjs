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
  const remove = screen.getByRole("button", { name: texts.newBatch.remove });
  assert.deepEqual([remove.disabled, remove.title], [true, texts.newBatch.removeWaits]);
  view.rerender({ files: [file("a.pdf"), file("late.pdf")] });
  finish(readOf(["a.pdf"]));
  await screen.findByRole("button", { name: found.continue });
  assert.equal(screen.getByRole("button", { name: found.continue }).disabled, true, "late.pdf is read first");
  assert.equal(statusOf("late.pdf"), found.notRead);
});

test("a PDF still looked at when the read ends keeps the batch on the list, and is listed there", async () => {
  let finish;
  let looked;
  useBackend({
    "plugin:dialog|open": () => ["C:/labels/late.pdf"],
    check_files: () => new Promise((resolve) => (looked = () => resolve([file("late.pdf")]))),
    read_labels: () => new Promise((resolve) => (finish = resolve)),
    discard_draft: () => null,
  });
  inWindow();
  let listed = [file("a.pdf")];
  const view = renderScreen({
    files: listed,
    onFiles: (files) => {
      listed = files;
      view.rerender({ files });
    },
    onPlan: (read) => view.rerender({ lastRead: read, draftOpen: true }),
  });
  // Chosen, then the read started before the file was looked at: the order a drop during a read gives.
  screen.getByRole("button", { name: texts.newBatch.addFiles }).click();
  await waitFor(() => assert.ok(looked));
  await press(texts.newBatch.read);
  await waitFor(() => assert.ok(finish));
  finish(readOf(["a.pdf"]));
  const next = await screen.findByRole("button", { name: found.continue });
  assert.equal(next.disabled, true);
  looked();
  await waitFor(() => assert.equal(listed.length, 2));
  assert.equal(statusOf("late.pdf"), found.notRead);
  assert.equal(next.disabled, true, "late.pdf is read first");
});

test("the screen left while it reads takes nothing of a read that still ends", async () => {
  let finish;
  useBackend({
    read_labels: () => new Promise((resolve) => (finish = resolve)),
    discard_draft: () => null,
  });
  inWindow();
  const view = renderScreen({ files: [file("a.pdf")] });
  await press(texts.newBatch.read);
  await waitFor(() => assert.ok(finish));
  view.unmount();
  // `renderScreen` fails the test when a read goes through.
  finish(readOf(["a.pdf"]));
  await new Promise((resolve) => setTimeout(resolve, 20));
});

test("a PDF dropped twice while its first drop is looked at is listed once", async () => {
  const waiting = [];
  useBackend({
    "plugin:dialog|open": () => ["C:/labels/late.pdf"],
    check_files: () => new Promise((resolve) => waiting.push(() => resolve([file("late.pdf")]))),
  });
  inWindow();
  let listed = [file("a.pdf")];
  const view = renderScreen({
    files: listed,
    onFiles: (files) => {
      listed = files;
      view.rerender({ files });
    },
  });
  const add = screen.getByRole("button", { name: texts.newBatch.addFiles });
  add.click();
  add.click();
  await waitFor(() => assert.ok(waiting.length > 0));
  await new Promise((resolve) => setTimeout(resolve, 20));
  for (const answer of waiting) {
    answer();
    await new Promise((resolve) => setTimeout(resolve, 20));
  }
  assert.deepEqual(listed.map((one) => one.name), ["a.pdf", "late.pdf"]);
});

test("the PDFs of the batch an amend redoes, chosen again where they were downloaded, are not listed twice", async () => {
  // The amend lists the data folder's copies under the name each was downloaded with.
  const own = { ...file("a.pdf"), path: "C:/data/2026-10-07/1 Input 01 0123456789ab.pdf" };
  const again = { ...file("a.pdf"), path: "C:/downloads/A.pdf", name: "A.pdf" };
  const renamed = { ...again, path: "C:/downloads/a (1).pdf", name: "a (1).pdf" };
  let picked = [again];
  useBackend({ "plugin:dialog|open": () => picked.map((one) => one.path), check_files: () => picked });
  inWindow();
  let listed = [own];
  const view = renderScreen({
    amend: 1,
    files: listed,
    onFiles: (files) => {
      listed = files;
      view.rerender({ files });
    },
  });
  const readLabels = () => screen.getByRole("button", { name: texts.newBatch.read });
  await press(texts.newBatch.addFiles);
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.deepEqual(listed, [own]);
  assert.equal(readLabels().disabled, false);

  // The same labels under another name are another download: listed and marked.
  picked = [renamed];
  await press(texts.newBatch.addFiles);
  await screen.findByText(texts.readProblems.mark.same_file(1));
  assert.equal(readLabels().disabled, true);
});
