// @vitest-environment jsdom
// New batch (new-batch.md): a file that cannot be read greys *Read labels* until it is taken off, and
// taking one file off takes only what was about it. The read never stops to ask: with no problem left
// the Sort screen opens; otherwise each file says what the read found in it, its warnings stand under
// it and the Problems card under the list. *Read labels* reads the files with problems first and shows
// them as soon as they are read; *Ignore and continue* goes on with the problems left.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { emitEvent, useBackend } from "./backend.mjs";
import { at, copy, file, fileReport, found, inWindow, line, order, press, readOf, removeFile, renderScreen, repeated, shownNames, statusOf, texts, troubled } from "./newBatchSetup.mjs";

test("a file that cannot be read greys Read labels until it is taken off", async () => {
  useBackend({});
  inWindow();
  renderScreen({ files: [file("a.pdf"), { ...file("b.pdf"), problem: "damaged" }] });
  assert.ok(screen.getByText(texts.readProblems.mark.damaged));
  assert.ok(screen.getByText(texts.readProblems.blocked(1)));
  assert.equal(screen.getByRole("button", { name: texts.newBatch.read }).disabled, true);

  await removeFile("b.pdf");
  assert.equal(screen.queryByText(texts.readProblems.blocked(1)), null);
  assert.equal(screen.getByRole("button", { name: texts.newBatch.read }).disabled, false);
});

test("a stopped read marks its files and keeps the read that stood; taking one off keeps the others' marks", async () => {
  useBackend({
    read_labels: () => {
      throw {
        problems: [
          { path: "C:/labels/a.pdf", kind: "locked" },
          { path: "C:/labels/c.pdf", kind: "used_in", batch: 2 },
        ],
        rules: null,
      };
    },
  });
  inWindow();
  renderScreen({ lastRead: troubled, draftOpen: true });

  await press(texts.newBatch.read);
  await screen.findByText(texts.readProblems.blocked(2));
  assert.ok(screen.getByText(found.problemsHead), "the read that stood is still shown");

  await removeFile("a.pdf");
  assert.ok(screen.getByText(texts.readProblems.blocked(1)));
  assert.ok(screen.getByText(texts.readProblems.mark.used_in(2)));
  assert.equal(screen.queryByText(texts.readProblems.mark.locked), null);
});

test("a rules file with a mistake stops the read and names its line", async () => {
  useBackend({
    read_labels: () => {
      throw {
        problems: [],
        rules: { file: "parser.toml", path: "D:/data/parser.toml", line: 7, text: "forms = [", reason: "unclosed array" },
      };
    },
    discard_draft: () => null,
  });
  inWindow();
  renderScreen({});
  await press(texts.newBatch.read);
  await screen.findByText(texts.readProblems.rules.title("parser.toml"));
  assert.ok(screen.getByText(texts.readProblems.rules.line(7), { exact: false }));
  assert.ok(screen.getByText("forms = [", { exact: false }));
});

test("after a read with problems each file says what it holds, its warnings under it, and the problems have Fix", async () => {
  useBackend({});
  inWindow();
  renderScreen({ lastRead: troubled, draftOpen: true });
  assert.deepEqual(shownNames(), ["1a.pdf", "3c.pdf", "2b.pdf"], "nothing found first, problems last, numbers kept");
  assert.equal(statusOf("a.pdf"), found.ok);
  assert.equal(statusOf("b.pdf"), found.problems(2));
  assert.equal(statusOf("c.pdf"), null, "warnings only: nothing beside the name, the lines under it");

  assert.ok(screen.getByText(found.problemsHead));
  assert.equal(screen.queryByText(found.warningsHead), null, "no Warnings card on New batch");
  assert.ok(screen.getByRole("button", { name: found.row.no_order_id(2) }));
  const slip = screen.getByRole("button", { name: found.row.no_slip(1) });
  assert.equal(slip.closest("li").querySelector(".name").textContent, "3c.pdf", "under its file");
  await fireEvent.click(slip);
  const under = [...slip.closest("li").querySelectorAll("tbody td")].map((cell) => cell.textContent.trim());
  assert.deepEqual(under, ["580000000000000001", "p. 3", ""], "its table: no File column");
  await fireEvent.click(slip);
  assert.equal(screen.getAllByRole("button", { name: found.fix }).length, 1, "a Fix on the problem's row only");

  const cells = () =>
    [...document.querySelectorAll(".part tbody tr")].map((row) => [...row.querySelectorAll("td")].map((cell) => cell.textContent.trim()));
  assert.deepEqual(cells(), [], "folded");
  await press(found.row.no_order_id(2));
  assert.deepEqual(
    cells(),
    [
      ["b.pdf", "p. 2", ""],
      ["b.pdf", "p. 5", ""],
    ],
    "pages with no Order ID: no Order ID column; the last takes the room left",
  );

  assert.ok(screen.getByRole("button", { name: found.ignore }));
  assert.equal(screen.getByRole("button", { name: texts.newBatch.read }).disabled, false, "Read labels reads again");
});

test("the cards follow the list: a file taken off takes them until the list is read again", async () => {
  useBackend({});
  inWindow();
  renderScreen({ lastRead: troubled, draftOpen: true });
  await removeFile("c.pdf");
  assert.equal(screen.queryByText(found.problemsHead), null);
  assert.equal(statusOf("a.pdf"), null);
  assert.equal(screen.queryByRole("button", { name: found.ignore }), null);
  assert.ok(screen.getByRole("button", { name: texts.newBatch.read }));
});

test("the repeated copies left out are a warning under their file whose table names the copy kept; a file chosen twice is marked", async () => {
  useBackend({
    "plugin:dialog|open": () => ["C:/downloads/a again.pdf"],
    check_files: () => [{ ...file("a again.pdf"), path: "C:/downloads/a again.pdf", sha256: "a.pdf" }],
  });
  inWindow();
  // Read from a, b, c: order 1 in a and b, order 2 in b and c, order 3 twice in c.
  const lastRead = readOf(["a.pdf", "b.pdf", "c.pdf"], {
    report: {
      summary: [line("repeats", 3)],
      files: [
        fileReport("a.pdf"),
        fileReport("b.pdf", [order("580000000000000001", 1, { kind: "repeat" })]),
        fileReport("c.pdf", [order("580000000000000002", 1, { kind: "repeat" }), order("580000000000000003", 2, { kind: "repeat" })]),
      ],
    },
    repeats: [
      repeated("580000000000000001", [copy(1, 1), copy(2, 2)]),
      repeated("580000000000000002", [copy(3, 2), copy(4, 3)]),
      repeated("580000000000000003", [copy(5, 3), copy(6, 3)]),
    ],
  });
  renderScreen({ lastRead, draftOpen: true });
  assert.ok(screen.getByRole("button", { name: found.continue }), "warnings only: Continue");
  const cells = (name) =>
    [...[...document.querySelectorAll("ul.files li")].find((item) => item.querySelector(".name").textContent.endsWith(name)).querySelectorAll("tbody tr")].map((row) =>
      [...row.querySelectorAll("td")].map((cell) => cell.textContent),
    );
  await press(found.row.repeats(1));
  await press(found.row.repeats(2));
  assert.deepEqual(cells("b.pdf"), [["580000000000000001", "p. 1", "a.pdf", "p. 1"]], "under each file, its own copies, its name not repeated");
  assert.deepEqual(
    cells("c.pdf"),
    [
      ["580000000000000002", "p. 1", "b.pdf", "p. 1"],
      ["580000000000000003", "p. 1", "c.pdf", "p. 1"],
    ],
    "a row a copy: its pages, and the copy kept by file and page",
  );

  await press(texts.newBatch.addFiles);
  const same = texts.readProblems.mark.same_file(1);
  await screen.findByText(same);
  assert.equal(screen.getByRole("button", { name: texts.newBatch.read }).disabled, true);
  await removeFile("a.pdf");
  assert.equal(screen.queryByText(same), null, "a is no longer listed, so the mark is not true");
});

test("Ignore and continue opens the Sort screen with the batch as it now is", async () => {
  const now = { ...troubled, report: { ...troubled.report, summary: [line("no_order_id", 1)] } };
  const calls = useBackend({ read_draft_again: () => now });
  inWindow();
  let planned = null;
  let continued = 0;
  renderScreen({ lastRead: troubled, draftOpen: true, onPlan: (read) => (planned = read), onContinue: () => (continued += 1) });
  assert.equal(screen.getByRole("button", { name: found.ignore }).classList.contains("primary"), false, "Read labels is the main way on");
  await press(found.ignore);
  await waitFor(() => assert.equal(continued, 1));
  assert.deepEqual(planned, now);
  assert.ok(calls.some((call) => call.command === "read_draft_again"));
});

test("with no problem left, Continue stands in Ignore's place, and Check finds nothing", async () => {
  const lastRead = readOf(["a.pdf"], { report: { summary: [line("no_slip", 1)], files: [fileReport("a.pdf", [order("580000000000000001", 1, { kind: "no_slip" })])] } });
  useBackend({ check_earlier: () => ({ ...lastRead, earlier: [] }) });
  inWindow();
  const view = renderScreen({
    files: [file("a.pdf")],
    lastRead,
    draftOpen: true,
    onResult: (result) => view.rerender({ lastRead: result }),
  });
  assert.equal(screen.queryByRole("button", { name: found.ignore }), null);
  assert.equal(screen.getByRole("button", { name: found.continue }).classList.contains("primary"), true);
  assert.equal(screen.queryByText(found.problemsHead), null);
  await press(texts.repeats.check);
  await screen.findByText(texts.repeats.earlierNone);
});

test("a read with warnings only opens the Sort screen at once", async () => {
  const result = readOf(["a.pdf"], { report: { summary: [line("no_slip", 1)], files: [fileReport("a.pdf")] } });
  const calls = useBackend({ read_labels: () => result, discard_draft: () => null });
  inWindow();
  let planned = null;
  let continued = 0;
  renderScreen({ files: [file("a.pdf")], onPlan: (read) => (planned = read), onContinue: () => (continued += 1) });
  await press(texts.newBatch.read);
  await waitFor(() => assert.equal(continued, 1));
  assert.deepEqual(planned, result);
  assert.deepEqual(
    calls.filter((call) => call.command.startsWith("d") || call.command === "read_labels").map((call) => call.command),
    ["discard_draft", "read_labels"],
    "a draft the screen does not know of is let go first",
  );
});

test("a read with a problem stays on the list and asks nothing", async () => {
  useBackend({ read_labels: () => troubled, question_page: () => null, discard_draft: () => null });
  inWindow();
  let planned = null;
  const view = renderScreen({
    onPlan: (read) => {
      planned = read;
      view.rerender({ lastRead: read, draftOpen: true });
    },
  });
  await press(texts.newBatch.read);
  await screen.findByText(found.problemsHead);
  assert.deepEqual(planned, troubled);
  assert.equal(screen.queryByText(texts.questions.orderId.title), null, "no question pops up");
});

test("Read labels reads the files with problems first, and shows them as soon as they are read", async () => {
  const fixed = readOf(["a.pdf", "b.pdf", "c.pdf"], {
    report: { summary: [line("no_slip", 1)], files: troubled.report.files.map((one) => (one.name === "b.pdf" ? fileReport("b.pdf") : one)) },
  });
  let finish;
  const calls = useBackend({ read_labels: () => new Promise((resolve) => (finish = resolve)) });
  inWindow();
  let planned = null;
  let continued = 0;
  renderScreen({ lastRead: troubled, draftOpen: true, onPlan: (read) => (planned = read), onContinue: () => (continued += 1) });
  await press(texts.newBatch.read);
  await waitFor(() => assert.ok(calls.some((call) => call.command === "read_labels")));
  assert.deepEqual(calls.find((call) => call.command === "read_labels").args, {
    paths: ["C:/labels/a.pdf", "C:/labels/b.pdf", "C:/labels/c.pdf"],
    first: ["C:/labels/b.pdf"],
    redo: null,
  });
  emitEvent("read-progress", { page: 2, pages: 12 });
  await screen.findByText(found.readingFirst(2, 4));
  assert.equal(statusOf("b.pdf"), found.reading);
  assert.equal(statusOf("a.pdf"), found.ok, "the rest as they stood");

  emitEvent("read-early", fixed);
  await waitFor(() => assert.equal(statusOf("b.pdf"), found.ok));
  assert.equal(statusOf("a.pdf"), found.reading);
  assert.equal(screen.queryByText(found.problemsHead), null, "the cards show the files as they now are");
  emitEvent("read-progress", { page: 9, pages: 12 });
  await screen.findByText(found.readingRest(9, 12));

  finish(fixed);
  await waitFor(() => assert.equal(continued, 1));
  assert.deepEqual(planned, fixed);
});

test("ticked, the read checks the 7 dates before, then opens the Sort screen", async () => {
  const result = readOf(["a.pdf"]);
  const checked = readOf(["a.pdf"], { earlier: [] });
  const calls = useBackend({ read_labels: () => result, check_earlier: () => checked, discard_draft: () => null });
  inWindow();
  let planned = null;
  let continued = 0;
  renderScreen({
    files: [file("a.pdf")],
    checkBefore: false,
    onPlan: (read) => (planned = read),
    onContinue: () => (continued += 1),
  });
  const tick = screen.getByLabelText(texts.repeats.checkBefore);
  assert.equal(tick.checked, false, "off for a new batch");
  await fireEvent.click(tick);
  await press(texts.newBatch.read);
  await waitFor(() => assert.equal(continued, 1));
  assert.deepEqual(planned, checked, "the Sort screen gets the read with what the check found");
  assert.equal(calls.filter((call) => call.command === "check_earlier").length, 1);
});

test("ticked, a check that fails keeps the read on the list with why", async () => {
  const result = readOf(["a.pdf"]);
  useBackend({
    read_labels: () => result,
    check_earlier: () => {
      throw "A date cannot be read.";
    },
    discard_draft: () => null,
  });
  inWindow();
  const view = renderScreen({
    files: [file("a.pdf")],
    checkBefore: true,
    onPlan: (read) => view.rerender({ lastRead: read, draftOpen: true }),
  });
  await press(texts.newBatch.read);
  await screen.findByText("A date cannot be read.");
  assert.ok(screen.getByRole("button", { name: texts.repeats.check }), "to check again");
});
