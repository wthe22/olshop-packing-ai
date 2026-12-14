// @vitest-environment jsdom
// New batch after a read (new-batch.md › Reading): taking one file off takes only what was about
// it. A stopped read's problems of the other files stay on their rows and in the line under the
// list; the repeats across files stay while two copies are still listed, numbered as the list now
// stands; a line about a file chosen twice goes with the listed one.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";

const { default: NewBatchScreen } = await import("../src/lib/NewBatchScreen.svelte");
const { texts } = await import("../src/texts.ts");

const file = (name) => ({
  path: `C:/labels/${name}`,
  name,
  sha256: name,
  size: 1,
  time: "09:00",
  pages: 4,
  used_in_batch: null,
});

// The screen's drop listener asks for the webview it runs in.
const inWindow = () => {
  window.__TAURI_INTERNALS__.metadata = {
    currentWindow: { label: "main" },
    currentWebview: { windowLabel: "main", label: "main" },
  };
};

// Render with the shell's part played here: the list it keeps comes back on each change.
function renderScreen(overrides) {
  const props = {
    day: "2026-10-07",
    today: "2026-10-07",
    batchNumber: 1,
    amend: null,
    files: [file("a.pdf"), file("b.pdf"), file("c.pdf")],
    onFiles: (files) => view.rerender({ ...props, files }),
    lastRead: null,
    draftOpen: false,
    onPlan: () => assert.fail("no read goes through here"),
    onStopped: () => {},
    onReviewRepeats: () => {},
    onCancel: () => {},
    ...overrides,
  };
  const view = render(NewBatchScreen, props);
  return view;
}

const removeFile = async (name) => {
  const row = screen.getByText(name).closest("li");
  await fireEvent.click(row.querySelector("button.remove"));
  await waitFor(() => assert.equal(screen.queryByText(name), null));
};

test("taking a file off keeps every other file's problems", async () => {
  useBackend({
    read_labels: () => {
      throw {
        problems: [
          { path: "C:/labels/a.pdf", pages: [1, 2], kind: "no_slip" },
          { path: "C:/labels/c.pdf", pages: [3], kind: "packing_list" },
        ],
      };
    },
  });
  inWindow();
  let stopped = 0;
  renderScreen({ onStopped: () => (stopped += 1) });

  await fireEvent.click(screen.getByText(texts.newBatch.read));
  await screen.findByText(texts.readProblems.stopped(2, 2), { exact: false });
  assert.equal(stopped, 1, "the shell hears the earlier draft is gone");

  await removeFile("a.pdf");

  assert.ok(screen.getByText(texts.readProblems.stopped(1, 1), { exact: false }));
  assert.ok(screen.getByText(texts.readProblems.problemName.packing_list, { exact: false }));
  assert.equal(screen.queryByText(texts.readProblems.problemName.no_slip, { exact: false }), null);
});

const copy = (n, file) => ({ copy: n, file, page_start: 1 });
const repeated = (id, copies) => ({ order_id: id, tracking_id: null, difference: null, copies, kept: copies[0].copy, by_hand: false });

test("repeats across files follow their files, and a file chosen twice is named while both are", async () => {
  useBackend({
    "plugin:dialog|open": () => ["C:/downloads/a again.pdf"],
    check_files: () => [{ ...file("a again.pdf"), path: "C:/downloads/a again.pdf", sha256: "a.pdf" }],
  });
  inWindow();
  // Read from a, b, c: order 1 in a and b, order 2 in b and c, order 3 twice in c.
  const group = {
    number: 1,
    files: [],
    choice: { kind: "keep_first" },
    by_hand: false,
    take_out: [],
    orders: [
      repeated("580000000000000001", [copy(1, 1), copy(2, 2)]),
      repeated("580000000000000002", [copy(3, 2), copy(4, 3)]),
      repeated("580000000000000003", [copy(5, 3), copy(6, 3)]),
    ],
  };
  const lastRead = {
    paths: ["C:/labels/a.pdf", "C:/labels/b.pdf", "C:/labels/c.pdf"],
    repeats: { orders: 3, extra_copies: 3, extra_pages: 3, files: 3, all_files: 3, groups: [group] },
  };
  renderScreen({ lastRead, draftOpen: true });
  assert.ok(screen.getByText(texts.repeats.review));
  assert.ok(screen.getByText(texts.repeats.alsoIn(2, [1, 3])), "b's orders are in a and c");

  await fireEvent.click(screen.getByText(texts.newBatch.addFiles));
  const same = texts.newBatch.sameFile("a again.pdf", "a.pdf");
  await screen.findByText(same);

  await removeFile("a.pdf");
  assert.equal(screen.queryByText(same), null, "a is no longer listed, so the line is not true");
  assert.equal(screen.queryByText(texts.repeats.review), null, "the open draft read another list");
  assert.ok(screen.getByText(texts.repeats.alsoIn(1, [2])), "b, now file 1: order 2 also in c");
  assert.ok(screen.getByText(texts.repeats.alsoIn(2, [1])), "c, now file 2: orders 2 and 3");
  assert.equal(screen.getAllByText("▌G1").length, 2);
});
