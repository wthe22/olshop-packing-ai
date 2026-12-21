// The New batch screen drawn with the shell's part played by the test, and the reads its tests use
// (new-batch.md): shared by the screen's tests.

import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

const { default: NewBatchScreen } = await import("../src/lib/NewBatchScreen.svelte");
const { texts } = await import("../src/texts.ts");

export { texts };
export const found = texts.findings;
export const file = (name) => ({
  path: `C:/labels/${name}`,
  name,
  sha256: name,
  size: 1,
  time: "09:00",
  pages: 4,
  used_in_batch: null,
  problem: null,
});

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
export const at = (input, page) => ({ input, page });
export const line = (kind, count, batches = []) => ({ kind, count, batches });
export const fileReport = (name, rows = [], extra = {}) => ({
  path: `C:/labels/${name}`,
  name,
  used_in: [],
  rows,
  ...extra,
});
export const noOrderId = (page) => ({ pages: [page, page], order_id: null, what: [{ kind: "not_read", reason: "no_order_id" }] });
export const order = (id, page, ...what) => ({ pages: [page, page], order_id: id, what });
export const copy = (n, file) => ({ copy: n, file, page_start: 1, page_end: 1, courier: "J&T Express", tracking_id: "JY0000001234" });
export const repeated = (id, copies, extra = {}) => ({
  order_id: id,
  difference: null,
  copies,
  kept: copies[0].copy,
  picked: false,
  saved: null,
  ...extra,
});
export const readOf = (names, extra) => ({
  inputs: names.map(file),
  repeats: [],
  saved_today: [],
  earlier: null,
  logos: [],
  couriers: ["J&T Express", "SiCepat"],
  courier_codes: ["jnt", "sicepat"],
  profiles: [
    { courier: "jnt", courier_name: "J&T Express", name: "Default" },
    { courier: "sicepat", courier_name: "SiCepat", name: "Default" },
  ],
  any_disabled: false,
  shops: { accounts: [], shops: [] },
  report: { summary: [], files: names.map((name) => fileReport(name)) },
  questions: { order_ids: [], tracking_ids: [], couriers: [] },
  ...extra,
});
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
      fileReport("c.pdf", [order("580000000000000001", 3, { kind: "no_slip" })]),
    ],
  },
  questions: { order_ids: [pageQuestion(2), pageQuestion(5)], tracking_ids: [], couriers: [] },
});
