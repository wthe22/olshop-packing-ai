// The New batch screen drawn with the shell's part played by the test, and the reads its tests use
// (new-batch.md): shared by the screen's tests.

import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

import { at, file, fileReport, line, noOrderId, readOf, reportRow } from "./fixtures.ts";

const { default: NewBatchScreen } = await import("../src/lib/NewBatchScreen.svelte");
const { texts } = await import("../src/texts.ts");

export * from "./fixtures.ts";
export { texts };
export const found = texts.findings;

// The screen's drop listener asks for the webview it runs in.
export const inWindow = () => {
  window.__TAURI_INTERNALS__.metadata = {
    currentWindow: { label: "main" },
    currentWebview: { windowLabel: "main", label: "main" },
  };
};

// Render with the shell's part played here: the list it keeps comes back on each change, and a read
// that went through stands as the last read with its draft open.
export function renderScreen(overrides) {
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
    onResult: () => assert.fail("nothing is checked"),
    onContinue: () => assert.fail("nothing goes on to the Sort screen"),
    onCancel: () => {},
    onView: () => assert.fail("no file is opened"),
    ...overrides,
  };
  const view = render(NewBatchScreen, props);
  return view;
}

// A file's row on the list, by its name; the findings' file tags name it too.
export const rowOf = (name) =>
  [...document.querySelectorAll("ul.files li")].find((row) => row.querySelector(".name").lastChild.textContent === name);

export const removeFile = async (name) => {
  await fireEvent.click(rowOf(name).querySelector("button.remove"));
  await waitFor(() => assert.equal(rowOf(name), undefined));
};

export const press = (name) => fireEvent.click(screen.getByRole("button", { name }));
// The status beside a file's name.
export const statusOf = (name) => rowOf(name).querySelector(".status")?.textContent ?? null;
export const shownNames = () =>
  [...document.querySelectorAll("ul.files li .name")].map((name) => name.lastChild.textContent);
// The marks beside a file's name, a solved one struck.
export const marksOf = (name) =>
  [...rowOf(name).querySelectorAll(".marks .chip")].map(
    (mark) => mark.textContent.trim() + (mark.classList.contains("solved") ? " struck" : ""),
  );

// a.pdf: nothing; b.pdf: pages 2 and 5 name no Order ID; c.pdf: an order with no packing list.
export const pageQuestion = (page) => ({ at: at(1, page), file: "b.pdf", last: page, guess: null });
export const troubled = readOf(["a.pdf", "b.pdf", "c.pdf"], {
  report: {
    summary: [line("no_order_id", 2), line("no_slip", 1)],
    files: [
      fileReport("a.pdf"),
      fileReport("b.pdf", [noOrderId(2), noOrderId(5)]),
      fileReport("c.pdf", [reportRow(3, "580000000000000001", { kind: "no_slip" })]),
    ],
  },
  questions: { order_ids: [pageQuestion(2), pageQuestion(5)], tracking_ids: [], couriers: [] },
});
