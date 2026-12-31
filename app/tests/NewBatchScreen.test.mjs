// @vitest-environment jsdom
// New batch (new-batch.md): a file that cannot be read greys *Read labels* until it is taken off, and
// taking one file off takes only what was about it. The read never stops to ask: with nothing found
// the Sort screen opens; otherwise each file shows the marks of its findings and the Problems and
// Warnings cards stand under the list; a file taken off or added takes nothing away, and one taken off
// is taken out of the batch, so the rest can still be fixed and gone on with. *Read labels*
// reads the files with problems first and shows them as soon as they are read; *Ignore and continue*
// goes on with the problems left, *Continue* with warnings only.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { emitEvent, useBackend } from "./backend.mjs";
import {
  at,
  copy,
  file,
  fileReport,
  found,
  inWindow,
  line,
  marksOf,
  noOrderId,
  reportRow,
  pageQuestion,
  press,
  readOf,
  removeFile,
  renderScreen,
  repeated,
  rowOf,
  shownNames,
  statusOf,
  texts,
  troubled,
} from "./newBatchSetup.mjs";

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
    take_off_file: () => readOf(["b.pdf", "c.pdf"]),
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
  assert.ok(screen.getByText(texts.readProblems.rules.help));
});

test("a rules file of a newer version stops the read, with no line to fix", async () => {
  const reason = "parser.toml was saved by a newer version of the app. Update the app to open it.";
  useBackend({
    read_labels: () => {
      throw { problems: [], rules: { file: "parser.toml", path: "D:/data/parser.toml", line: 0, text: "", reason } };
    },
    discard_draft: () => null,
  });
  inWindow();
  renderScreen({});
  await press(texts.newBatch.read);
  await screen.findByText(reason);
  assert.equal(screen.queryByText(texts.readProblems.rules.help), null);
});

// The words of a finding's line, `left` the files whose copies are left out by number.
const said = (kind, count, left = []) => found.finding({ kind, count, batches: [], left });
const lineOf = (mark) => document.getElementById(`finding-${mark}`);

test("after a read each file shows its marks or OK; the Problems and Warnings cards under the list, a Fix on each problem", async () => {
  useBackend({});
  inWindow();
  const view = renderScreen({ lastRead: troubled, draftOpen: true });
  assert.deepEqual(shownNames(), ["a.pdf", "b.pdf", "c.pdf"], "in the order added");
  assert.equal(statusOf("a.pdf"), found.ok);
  assert.deepEqual(marksOf("b.pdf"), ["P1"]);
  assert.deepEqual(marksOf("c.pdf"), ["W1"]);

  assert.ok(screen.getByText(found.problemsHead));
  assert.ok(screen.getByText(found.warningsHead));
  assert.equal(screen.getAllByRole("button", { name: found.fix }).length, 1, "a Fix on the problem's line only");
  const tags = (mark) => [...lineOf(mark).querySelectorAll(".tag")].map((tag) => tag.textContent);
  assert.deepEqual(tags("P1"), ["2b.pdf"], "its file by number and name");

  const cells = () =>
    [...document.querySelectorAll(".lines tbody tr")].map((row) => [...row.querySelectorAll("td")].map((cell) => cell.textContent.trim()));
  assert.deepEqual(cells(), [], "folded");
  await press(said("no_order_id", 2));
  assert.deepEqual(cells(), [
    ["b.pdf", "p. 2", ""],
    ["b.pdf", "p. 5", ""],
  ]);
  await press(said("no_slip", 1));
  assert.deepEqual(cells().slice(2), [["580000000000000001", "c.pdf", "p. 3", ""]]);
  await view.rerender({ lastRead: { ...troubled } });
  assert.deepEqual(cells(), [], "a new read, numbered again, opens none");

  assert.ok(screen.getByRole("button", { name: found.ignore }));
  assert.equal(screen.getByRole("button", { name: texts.newBatch.read }).disabled, false, "Read labels reads again");
});

// The batch after × on a.pdf of `troubled`: b.pdf and c.pdf, numbered afresh from 0.
const withoutA = readOf(["b.pdf", "c.pdf"], {
  report: {
    summary: [line("no_order_id", 2), line("no_slip", 1)],
    files: [
      fileReport("b.pdf", [noOrderId(2), noOrderId(5)]),
      fileReport("c.pdf", [reportRow(3, "580000000000000001", { kind: "no_slip" })]),
    ],
  },
  questions: { order_ids: [2, 5].map((page) => ({ ...pageQuestion(page), at: at(0, page) })), tracking_ids: [], couriers: [] },
});

test("× takes the file out of the batch: its findings struck, numbers kept, the rest fixed and gone on with; a file added holds going on only", async () => {
  const withoutB = readOf(["a.pdf", "c.pdf"], {
    report: { summary: [line("no_slip", 1)], files: [fileReport("a.pdf"), fileReport("c.pdf", [reportRow(3, "580000000000000001", { kind: "no_slip" })])] },
  });
  const calls = useBackend({ "plugin:dialog|open": () => ["C:/labels/d.pdf"], check_files: () => [file("d.pdf")], take_off_file: () => withoutB });
  inWindow();
  renderScreen({ lastRead: troubled, draftOpen: true });
  await removeFile("b.pdf");
  assert.deepEqual(calls.filter((call) => call.command === "take_off_file").map((call) => call.args), [{ path: "C:/labels/b.pdf" }]);
  assert.ok(lineOf("P1").classList.contains("solved"), "its file taken off: solved, still shown");
  assert.equal(lineOf("P1").querySelector(".fix"), null, "no Fix on a solved line");
  assert.ok(lineOf("P1").querySelector(".tag.gone"), "the file crossed out");
  assert.deepEqual(marksOf("c.pdf"), ["W1"]);
  const go = screen.getByRole("button", { name: found.continue });
  await waitFor(() => assert.equal(go.disabled, false, "no problem left: going on needs no read"));
  assert.equal(document.querySelector("p.unread"), null, "nothing waits for Read labels");
  assert.ok(go.classList.contains("primary"));
  assert.equal(screen.getByRole("button", { name: texts.repeats.check }).disabled, false);

  await press(texts.newBatch.addFiles);
  await waitFor(() => assert.ok(rowOf("d.pdf")));
  assert.equal(statusOf("d.pdf"), found.notRead);
  assert.ok(screen.getByText(found.unread(1)), "a file not read: going on waits for Read labels");
  assert.equal(go.disabled, true);
  assert.equal(go.title, found.unreadTitle);
  assert.equal(screen.getByRole("button", { name: texts.repeats.check }).disabled, false, "Check works on what was read");
  assert.ok(screen.getByRole("button", { name: texts.newBatch.read }).classList.contains("primary"));
  const number = (name) => rowOf(name).querySelector(".number").textContent;
  assert.deepEqual(["a.pdf", "c.pdf", "d.pdf"].map(number), ["1", "3", "4"], "numbers do not shift; d is the next");

  await removeFile("d.pdf");
  assert.equal(document.querySelector("p.unread"), null);
  assert.equal(go.disabled, false, "the file added taken off: going on is back");
  assert.equal(calls.filter((call) => call.command === "take_off_file").length, 1, "d was never in the batch");
});

test("a file added changes no problem: Fix still works, only going on waits for Read labels", async () => {
  useBackend({ "plugin:dialog|open": () => ["C:/labels/d.pdf"], check_files: () => [file("d.pdf")] });
  inWindow();
  renderScreen({ lastRead: troubled, draftOpen: true });
  await press(texts.newBatch.addFiles);
  await waitFor(() => assert.ok(rowOf("d.pdf")));
  assert.equal(lineOf("P1").querySelector(".fix").disabled, false, "the problem is still there to fix");
  assert.equal(lineOf("P1").classList.contains("solved"), false);
  const ignore = screen.getByRole("button", { name: found.ignore });
  assert.equal(ignore.disabled, true);
  assert.ok(screen.getByText(found.unread(1)));
  await removeFile("d.pdf");
  assert.equal(ignore.disabled, false);
  assert.equal(document.querySelector("p.unread"), null);
});

test("after × a problem in another file is fixed in the batch as it now is, its file numbered afresh", async () => {
  useBackend({ take_off_file: () => withoutA });
  inWindow();
  renderScreen({ lastRead: troubled, draftOpen: true });
  await removeFile("a.pdf");
  const fix = lineOf("P1").querySelector(".fix");
  await waitFor(() => assert.equal(fix.disabled, false, "b.pdf is file 1 of the batch now, its questions there"));
  assert.equal(lineOf("P1").classList.contains("solved"), false);
  assert.deepEqual(marksOf("b.pdf"), ["P1"]);
  assert.equal(document.querySelector("p.unread"), null);
  assert.equal(screen.getByRole("button", { name: found.ignore }).disabled, false);
});

test("repeated orders are one finding per set of files; a hover lights them, a mark goes to its line", async () => {
  useBackend({
    "plugin:dialog|open": () => ["C:/downloads/a again.pdf"],
    check_files: () => [{ ...file("a again.pdf"), path: "C:/downloads/a again.pdf", sha256: "a.pdf" }],
    take_off_file: () =>
      readOf(["b.pdf", "c.pdf"], {
        repeats: [
          repeated("580000000000000002", [copy(3, 1), copy(4, 2)]),
          repeated("580000000000000003", [copy(5, 2), copy(6, 2)]),
        ],
      }),
  });
  inWindow();
  // Read from a, b, c: order 1 in a and b, order 2 in b and c, order 3 twice in c.
  const lastRead = readOf(["a.pdf", "b.pdf", "c.pdf"], {
    report: {
      summary: [line("repeats", 3)],
      files: [
        fileReport("a.pdf"),
        fileReport("b.pdf", [reportRow(1, "580000000000000001", { kind: "repeat" })]),
        fileReport("c.pdf", [reportRow(1, "580000000000000002", { kind: "repeat" }), reportRow(2, "580000000000000003", { kind: "repeat" })]),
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
  assert.deepEqual(marksOf("a.pdf"), ["W1"]);
  assert.deepEqual(marksOf("b.pdf"), ["W1", "W2"]);
  assert.deepEqual(marksOf("c.pdf"), ["W2", "W3"]);
  assert.ok(screen.getByRole("button", { name: said("repeats", 1, [2]) }));
  assert.equal(screen.getAllByRole("button", { name: said("repeats", 1, [3]) }).length, 2, "two sets of files, two lines");

  await fireEvent.mouseEnter(rowOf("b.pdf"));
  assert.deepEqual(["W1", "W2", "W3"].map((mark) => lineOf(mark).classList.contains("lit")), [true, true, false]);
  await fireEvent.mouseLeave(rowOf("b.pdf"));
  await fireEvent.mouseEnter(lineOf("W2"));
  assert.deepEqual(["a.pdf", "b.pdf", "c.pdf"].map((name) => rowOf(name).classList.contains("lit")), [false, true, true]);
  await fireEvent.mouseLeave(lineOf("W2"));
  await fireEvent.click(rowOf("c.pdf").querySelector(".marks .chip"));
  await waitFor(() => assert.ok(lineOf("W2").classList.contains("flash"), "the mark goes to its line"));

  await press(texts.newBatch.addFiles);
  const same = texts.readProblems.mark.same_file(1);
  await screen.findByText(same);
  assert.equal(screen.getByRole("button", { name: texts.newBatch.read }).disabled, true);
  await removeFile("a.pdf");
  assert.equal(screen.queryByText(same), null, "a is no longer listed, so the mark is not true");
  assert.deepEqual(marksOf("b.pdf"), ["W1 struck", "W2"], "order 1 is left in one listed file");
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
  const lastRead = readOf(["a.pdf"], { report: { summary: [line("no_slip", 1)], files: [fileReport("a.pdf", [reportRow(1, "580000000000000001", { kind: "no_slip" })])] } });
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

test("a read that found nothing opens the Sort screen at once", async () => {
  const result = readOf(["a.pdf"]);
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

test("a read with warnings only stays on the list until Continue", async () => {
  const warned = readOf(["a.pdf"], {
    report: { summary: [line("no_slip", 1)], files: [fileReport("a.pdf", [reportRow(1, "580000000000000001", { kind: "no_slip" })])] },
  });
  useBackend({ read_labels: () => warned, read_draft_again: () => warned, discard_draft: () => null });
  inWindow();
  let continued = 0;
  const view = renderScreen({
    files: [file("a.pdf")],
    onPlan: (read) => view.rerender({ lastRead: read, draftOpen: true }),
    onContinue: () => (continued += 1),
  });
  await press(texts.newBatch.read);
  await screen.findByText(found.warningsHead);
  assert.deepEqual([marksOf("a.pdf"), continued], [["W1"], 0]);
  assert.equal(screen.getByRole("button", { name: found.continue }).classList.contains("primary"), true);
  await press(found.continue);
  await waitFor(() => assert.equal(continued, 1));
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
    report: { summary: [], files: ["a.pdf", "b.pdf", "c.pdf"].map((name) => fileReport(name)) },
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
    day: "2026-10-07",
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

test("Open shows a file in the app's viewer at any time; a finding's pages open its file at the first of them", async () => {
  let finish;
  const withoutB = readOf(["a.pdf", "c.pdf"], { report: { summary: [], files: [fileReport("a.pdf"), fileReport("c.pdf")] } });
  const calls = useBackend({ take_off_file: () => withoutB, read_labels: () => new Promise((resolve) => (finish = resolve)) });
  inWindow();
  const viewed = [];
  let continued = 0;
  renderScreen({
    lastRead: troubled,
    draftOpen: true,
    onView: (file, page) => viewed.push([file.path, page]),
    onPlan: () => {},
    onContinue: () => (continued += 1),
  });
  const open = (name) => fireEvent.click(rowOf(name).querySelector("button.open"));
  await open("a.pdf");
  await press(said("no_order_id", 2));
  await fireEvent.click(screen.getByRole("button", { name: "p. 5" }));
  assert.equal(screen.getByRole("button", { name: "p. 5" }).title, found.openAt);
  assert.deepEqual(viewed, [
    ["C:/labels/a.pdf", 1],
    ["C:/labels/b.pdf", 5],
  ]);

  await removeFile("b.pdf");
  await fireEvent.click(screen.getByRole("button", { name: "p. 2" }));
  assert.deepEqual(viewed.at(-1), ["C:/labels/b.pdf", 2], "a struck line still opens its file");

  await press(texts.newBatch.read);
  await waitFor(() => assert.ok(calls.some((call) => call.command === "read_labels")));
  assert.equal(rowOf("c.pdf").querySelector("button.remove").disabled, true);
  await open("c.pdf");
  assert.deepEqual(viewed.at(-1), ["C:/labels/c.pdf", 1], "while the labels are read too");
  finish(withoutB);
  await waitFor(() => assert.equal(continued, 1));
});
