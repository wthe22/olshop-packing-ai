// @vitest-environment jsdom
// The Day screen drawn and pressed: the date's counts, a batch card with its group PDFs, its
// warnings, errors, left-out copies and inputs missing or changed folded in its foot, Amend and Revert
// on the newest batch only, and what read-only, an archived date and a past date take away. Every press is handed
// to the shell, which the test stands in for, but *Check* under the cards, which asks the back end for
// the date's orders saved before.
//
// Run in `app/`: `npm test`.

import { afterEach, test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";
import { batchView, dayOverview, groupPdf } from "./fixtures.ts";

const { default: DayScreen } = await import("../src/lib/DayScreen.svelte");
const { texts } = await import("../src/texts.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { startTexts } = await import("../src/startTexts.ts");

const words = texts.day;

afterEach(() => {
  access.readOnly = false;
  access.date = false;
  access.archived = false;
  access.edited = null;
});


// The screen with every callback recorded as `[name, ...its arguments]`.
function draw(props) {
  const pressed = [];
  const record =
    (name) =>
    (...args) =>
      pressed.push([name, ...args]);
  render(DayScreen, {
    day: "2026-10-07",
    today: "2026-10-07",
    overview: null,
    dataFolder: "D:\\Packing\\packing-data",
    saved: null,
    amending: false,
    reading: null,
    onOpen: record("open"),
    onOpenOutput: record("openOutput"),
    onPrint: record("print"),
    onOpenFolder: record("openFolder"),
    onUnsend: record("unsend"),
    onSetPrinted: record("printed"),
    onNewBatch: record("newBatch"),
    onSummary: record("summary"),
    onReprint: record("reprint"),
    onAmend: record("amend"),
    onRevert: record("revert"),
    onFiles: record("files"),
    onReadAgain: record("readAgain"),
    ...props,
  });
  return pressed;
}

const button = (name) => screen.getByRole("button", { name });

test("before the overview is read it says Loading, and the day's buttons wait", () => {
  draw({});
  assert.ok(screen.getByText(words.loading));
  assert.equal(button(words.daySummary).disabled, true);
});

test("a reminder stands under the group PDF its label is in, its page opening the PDF there", async () => {
  const reminders = [{ order_id: "580000000000000001", first_page: 5, last_page: 6, notes: "Black, not pink." }];
  const deleted = groupPdf("JX", { problem: "deleted", reminders: [{ ...reminders[0], first_page: 12, last_page: 12 }] });
  const pressed = draw({ overview: dayOverview([batchView(1, { pdfs: [groupPdf("SN", { reminders }), deleted] })]) });
  assert.equal(screen.getAllByText("Black, not pink.").length, 2);
  await fireEvent.click(button("pages 5–6"));
  assert.deepEqual(pressed, [["openOutput", "1-SN.pdf", 5]]);
  assert.equal(screen.getByText("page 12").tagName, "SPAN", "nothing to open: its PDF was deleted");
});

test("a date with nothing saved says so", () => {
  draw({ overview: dayOverview() });
  assert.ok(screen.getByText(words.nothing));
  assert.equal(button(words.daySummary).disabled, true);
  assert.equal(screen.queryByRole("button", { name: texts.repeats.check }), null, "no order to check");
});

test("Reprint is on while a group PDF of the date can be printed, and gone where Print is", async () => {
  const reprint = () => screen.queryByRole("button", { name: texts.reprint.open });
  const of = (problem) => ({ overview: dayOverview([batchView(1, { pdfs: [groupPdf("SN", { problem }), groupPdf("JX", { problem: "missing" })] })]) });
  const pressed = draw(of("gone"));
  await fireEvent.click(reprint());
  assert.deepEqual(pressed.map(([name]) => name), ["reprint"]);
  cleanup();

  draw(of("deleted"));
  assert.deepEqual([reprint().disabled, reprint().title], [true, texts.reprint.nonePrintable]);
  cleanup();

  for (const locked of ["readOnly", "date", "archived"]) {
    access[locked] = true;
    draw(of(null));
    assert.equal(reprint(), null, locked);
    access[locked] = false;
    cleanup();
  }
});

// The rows of the table the dates before open: each cell's text, a row a line.
const rows = () =>
  screen.getAllByRole("row").map((row) => [...row.querySelectorAll("th, td")].map((cell) => cell.textContent));

test("Check, under the cards, folds the orders saved on the 7 dates before into a table, an order a row", async () => {
  const held = (page_start, page_end) => ({ file: { path: "C:/data/1.pdf", name: "labels.pdf" }, page_start, page_end });
  const calls = useBackend({
    check_day_before: () => [
      { order_id: "580000000000000105", day: "2026-10-06", batch: 1, difference: "courier", ...held(2, 3) },
      { order_id: "580000000000000104", day: "2026-10-02", batch: 1, difference: "tracking_id", ...held(1, 1) },
      { order_id: "580000000000000104", day: "2026-10-05", batch: 2, difference: null, ...held(1, 1) },
    ],
  });
  draw({ overview: dayOverview([batchView(1)]) });
  const card = screen.getByText(words.batch(1)).closest("section");
  const head = screen.getByText(texts.repeats.earlierHead + ":");
  assert.ok(card.compareDocumentPosition(head) & Node.DOCUMENT_POSITION_FOLLOWING, "under the batch cards");
  assert.ok(screen.getByText(texts.repeats.earlierNotChecked));
  await fireEvent.click(button(texts.repeats.check));
  assert.deepEqual(calls.at(-1), { command: "check_day_before", args: { day: "2026-10-07" } });
  const fold = await screen.findByRole("button", { name: texts.repeats.earlierFound(2) });
  assert.equal(fold.getAttribute("aria-expanded"), "false", "folded at first, two orders");
  assert.equal(screen.queryByText(texts.repeats.earlierHead), null, "the fold line is the only head");
  assert.ok(screen.getByText(texts.repeats.earlierSomeDiffer(2)), "the counts on the fold line");
  assert.ok(fold.textContent.endsWith("▸"));
  assert.equal(screen.queryByRole("button", { name: texts.repeats.check }), null, "checked");
  await fireEvent.click(fold);
  assert.ok(fold.textContent.endsWith("▾"));
  const columns = texts.repeats.earlierColumns;
  assert.deepEqual(
    rows().slice(-3),
    [
      [columns.order, columns.file, columns.pages, columns.savedOn, columns.label],
      ["580000000000000104", "labels.pdf", "p. 1", "Fri 2, Mon 5 Oct", texts.repeats.earlierDiffers("tracking_id", "Fri 2 Oct")],
      ["580000000000000105", "labels.pdf", "p. 2–3", "Tue 6 Oct", texts.repeats.earlierDiffers("courier", null)],
    ],
    "one row an order, page by page; its input PDF and pages, its dates one by one, no batch, and which date differs",
  );
  assert.equal(document.querySelector(".fold .tag"), null, "no file number on the Day screen");
});

test("Check that finds nothing says none", async () => {
  useBackend({ check_day_before: () => [] });
  draw({ overview: dayOverview([batchView(1)]) });
  await fireEvent.click(button(texts.repeats.check));
  await screen.findByText(texts.repeats.earlierNone);
  assert.equal(screen.queryByRole("button", { name: texts.repeats.check }), null);
});

test("a batch card lists its group PDFs, and its buttons hand the batch to the shell", async () => {
  const two = batchView(2);
  const pressed = draw({ overview: dayOverview([two, batchView(1)]) });
  assert.ok(screen.getByText(words.batch(2)));
  assert.ok(screen.getByText("2-SN"));
  assert.equal(screen.getAllByText("Group JX").length, 2);

  await fireEvent.click(button(words.daySummary));
  await fireEvent.click(screen.getAllByRole("button", { name: words.summary })[0]);
  await fireEvent.click(button(words.amend));
  await fireEvent.click(button(words.revert));
  await fireEvent.click(button(words.newBatch));
  assert.deepEqual(
    pressed.map(([name, arg]) => [name, typeof arg === "object" && arg !== null ? arg.batch : arg]),
    [
      ["summary", null],
      ["summary", 2],
      ["amend", 2],
      ["revert", 2],
      ["newBatch", undefined],
    ],
  );
  // Only the newest batch can be amended or reverted.
  assert.equal(screen.getAllByRole("button", { name: words.amend }).length, 1);
});

test("the Printed tick hands its group PDF and the new state to the shell", async () => {
  const pressed = draw({ overview: dayOverview([batchView(1)]) });
  await fireEvent.click(screen.getByRole("checkbox", { name: words.printedLabel("1-SN.pdf") }));
  const [name, card, row, printed] = pressed[0];
  assert.deepEqual([name, card.batch, row.group, printed], ["printed", 1, "SN", true]);
});

test("a group PDF's ▸ lists its order contents in printing order", async () => {
  draw({ overview: dayOverview([batchView(1, { pdfs: [groupPdf("SN")] })]) });
  assert.equal(screen.queryByText("Blue cup"), null);
  await fireEvent.click(button(texts.plan.expand));
  assert.deepEqual(
    [...document.querySelectorAll(".contents tbody :is(.number, .item-line > *, .num)")].map((cell) => cell.textContent),
    ["SN-1", "×1", "Blue cup", "Large", "CUP-BLUE-L", "2"],
    "its number, then its quantity, name, variation, SKU and orders apart",
  );
});

test("warnings, errors and left-out copies and pages open under the card at a press", async () => {
  const card = batchView(1, {
    warnings: ["A page has no tracking ID"],
    errors: ["1-SN.pdf has one page too few"],
    left_out: [
      {
        order_id: "580000000000000001",
        input: "labels.pdf",
        page_start: 3,
        page_end: 3,
        reason: "saved_earlier",
        batch: 1,
      },
    ],
    left_out_pages: [{ input: "labels.pdf", page_start: 1, page_end: 2, reason: "not_a_label" }],
  });
  draw({ overview: dayOverview([card]) });
  assert.equal(screen.queryByText("A page has no tracking ID"), null);
  await fireEvent.click(button(words.warnings(1)));
  await fireEvent.click(button(words.savedWithErrors(1)));
  await fireEvent.click(button(texts.repeats.leftOut(1, 2)));
  assert.equal(button(words.warnings(1)).getAttribute("aria-expanded"), "true");
  assert.ok(button(words.warnings(1)).textContent.endsWith("▾"), "an open fold turns its mark");
  assert.ok(screen.getByText("A page has no tracking ID"));
  assert.ok(screen.getByText("1-SN.pdf has one page too few"));
  const columns = texts.repeats.leftOutColumns;
  const table = rows().slice(-4);
  assert.deepEqual(
    table,
    [
      [columns.order, columns.leftOut, "", columns.kept, ""],
      ["580000000000000001", "labels.pdf", "p. 3", "batch 1's copy", ""],
      [columns.pages, "", columns.why],
      ["labels.pdf", "p. 1–2", texts.day.pageReason("not_a_label")],
    ],
    "the copies left out as a table, as on New batch and the Sort screen, then the pages in no copy; pages in a column of their own",
  );
  assert.equal(screen.getAllByTitle("labels.pdf").length, 2, "a file name shown whole on hover");
  const heads = [words.warningsHead, words.errorsHead, words.leftOutHead].map((head) => screen.getByText(head));
  assert.ok(
    heads[2].compareDocumentPosition(heads[1]) & Node.DOCUMENT_POSITION_FOLLOWING &&
      heads[1].compareDocumentPosition(heads[0]) & Node.DOCUMENT_POSITION_FOLLOWING,
    "each open list under its head, in the order of the folds",
  );
});

test("a batch with no warnings says none", () => {
  draw({ overview: dayOverview([batchView(1)]) });
  assert.ok(screen.getByText(words.warningsNone));
});

test("on a date ahead of today New batch is muted and says why, with no switch", () => {
  draw({ day: "2026-10-08", overview: dayOverview([batchView(1)]) });
  assert.ok(button(words.newBatch).classList.contains("muted"));
  assert.equal(screen.queryByRole("switch"), null);
});

test("a past date opens read only: what would change it is off until the switch at the page's foot is", async () => {
  const reminders = [{ order_id: "580000000000000001", first_page: 5, last_page: 5, notes: "Black, not pink." }];
  const gone = groupPdf("JX", { problem: "gone", reminders });
  const sent = groupPdf("SN", { sent: "09:14" });
  draw({ day: "2026-10-06", overview: dayOverview([batchView(1, { pdfs: [sent, gone] })]) });
  const off = () => [
    button(words.newBatch),
    button(words.amend),
    button(words.revert),
    button(words.unsendLabel("1-SN.pdf")),
    screen.getByRole("checkbox", { name: words.printedLabel("1-SN.pdf") }),
  ];
  assert.deepEqual(off().map((item) => [item.disabled, item.title]), off().map(() => [true, words.lockedTitle]));
  const again = () => screen.getAllByTitle(words.goneLocked);
  assert.deepEqual(again().map((item) => [item.textContent, item.disabled]), [
    [words.print, true],
    [words.open, true],
  ]);
  assert.equal(screen.getByText("page 5").tagName, "SPAN", "no link that would make the PDF again");
  assert.equal(button(texts.reprint.open).disabled, false, "the other PDF can be reprinted");
  assert.equal(screen.getAllByRole("button", { name: words.print })[0].disabled, false, "Print still prints");

  const turn = screen.getByRole("switch", { name: words.readOnly });
  assert.equal(turn.getAttribute("aria-checked"), "true");
  const card = screen.getByText(words.batch(1)).closest("section");
  assert.ok(card.compareDocumentPosition(turn) & Node.DOCUMENT_POSITION_FOLLOWING, "after the batches");
  await fireEvent.click(turn);
  assert.equal(turn.getAttribute("aria-checked"), "false");
  assert.ok(screen.getByText(words.editMode));
  assert.deepEqual(off().map((item) => item.disabled), off().map(() => false));
  assert.equal(button(words.newBatch).classList.contains("muted"), false);
  assert.equal(button(words.newBatch).title, "");
  assert.deepEqual(
    screen.getAllByTitle(words.notInFolder).map((item) => item.disabled),
    [false, false],
  );

  await fireEvent.click(turn);
  assert.equal(button(words.amend).disabled, true, "on again");
});

test("a past date with nothing to make again has no PDF to reprint while read only", () => {
  draw({ day: "2026-10-06", overview: dayOverview([batchView(1, { pdfs: [groupPdf("SN", { problem: "gone" })] })]) });
  assert.equal(button(texts.reprint.open).disabled, true);
});

test("read-only: no New batch, no Amend or Revert, the Printed tick is off, and the line says why", () => {
  access.readOnly = true;
  draw({ overview: dayOverview([batchView(1)]) });
  assert.equal(screen.queryByRole("button", { name: words.newBatch }), null);
  assert.equal(screen.queryByRole("button", { name: words.amend }), null);
  assert.equal(screen.getByRole("checkbox", { name: words.printedLabel("1-SN.pdf") }).disabled, true);
  cleanup();
  draw({ day: "2026-10-06", overview: dayOverview([batchView(1)]) });
  assert.equal(screen.queryByRole("switch"), null, "a past date: nothing to switch off");
});

test("read-only mode, or a date read only until the app starts again, greys the Printed tick and the Open of a PDF not in the folder, and says why", () => {
  const reminders = [{ order_id: "580000000000000001", first_page: 5, last_page: 5, notes: "Black, not pink." }];
  const pdfs = [groupPdf("SN"), groupPdf("JX", { problem: "gone", reminders })];
  // Read-only mode on today, and Read only of the date's files on a past date, whose switch is not shown.
  const cases = [
    ["2026-10-07", true, startTexts.dayLine, words.goneReadOnlyMode],
    ["2026-10-06", false, words.dateReadOnly, words.goneReadOnly],
  ];
  for (const [day, readOnly, tickTitle, openTitle] of cases) {
    access.readOnly = readOnly;
    access.date = !readOnly;
    draw({ day, overview: dayOverview([batchView(1, { pdfs })]) });
    const ticks = ["1-SN.pdf", "1-JX.pdf"].map((file) => screen.getByRole("checkbox", { name: words.printedLabel(file) }));
    assert.deepEqual(ticks.map((tick) => [tick.disabled, tick.title]), ticks.map(() => [true, tickTitle]), day);
    const open = screen.getByTitle(openTitle);
    assert.deepEqual([open.textContent, open.disabled, open.classList.contains("muted")], [words.open, true, false], day);
    assert.equal(screen.queryByRole("button", { name: words.print }), null, day);
    assert.equal(screen.getByText("page 5").tagName, "SPAN", "no link that would make the PDF again");
    cleanup();
  }
});

test("an archived date offers no New batch and says it is archived", () => {
  access.archived = true;
  draw({ overview: dayOverview([batchView(1)]) });
  assert.equal(screen.queryByRole("button", { name: words.newBatch }), null);
  assert.ok(screen.getByText(texts.archive.dayLine));
});

test("an output not in the folder greys its Print and Open, which still make it again", async () => {
  const gone = groupPdf("JX", { problem: "gone" });
  const pressed = draw({ overview: dayOverview([batchView(1, { pdfs: [groupPdf("SN"), gone] })]) });
  const greyed = screen.getAllByTitle(words.notInFolder);
  assert.deepEqual(
    greyed.map((button) => [button.textContent, button.classList.contains("muted")]),
    [
      [words.print, true],
      [words.open, true],
    ],
  );
  assert.equal(screen.queryByText(/⚠/), null, "no warning mark");
  await fireEvent.click(greyed[1]);
  assert.deepEqual(pressed.at(-1), ["openOutput", "1-JX.pdf"]);
});

test("an output that cannot be made again says missing, and one of a cleaned-up date deleted, with no button", () => {
  const missing = groupPdf("JX", { problem: "missing" });
  const deleted = groupPdf("SN", { problem: "deleted" });
  draw({ overview: dayOverview([batchView(1, { pdfs: [deleted, missing] })]) });
  assert.ok(screen.getByTitle(words.missingTitle).textContent.includes(words.missing));
  assert.ok(screen.getByText(words.deleted));
  assert.equal(screen.queryByRole("button", { name: words.open }), null, "nothing to do");
  assert.equal(screen.queryByRole("button", { name: words.print }), null);
});

test("a saved note, Amend's read progress and the damage are shown", () => {
  draw({
    overview: dayOverview([batchView(1)], { damage: "orders.csv cannot be read" }),
    saved: "Batch 1 saved",
    amending: true,
    reading: { page: 3, pages: 10 },
  });
  for (const name of [words.newBatch, words.amend, words.revert]) {
    assert.equal(button(name).disabled, true, `${name} waits for the amend's read`);
  }
  assert.ok(screen.getByText("Batch 1 saved"));
  assert.ok(screen.getByText(words.amendReading(3, 10)));
  assert.equal(words.amendReading(0, 0), "Reading the batch's labels", "no count before the first page");
  assert.ok(screen.getByText("orders.csv cannot be read"));
});

test("a batch's input PDFs missing or changed are a fold of its foot, each kind's files under its words", async () => {
  const inputs = { inputs_missing: ["labels_1.pdf"], inputs_changed: ["labels_2.pdf", "labels_3.pdf"] };
  draw({ overview: dayOverview([batchView(2), batchView(1, inputs)]) });
  assert.equal(screen.getAllByRole("button", { name: /input PDF/ }).length, 1, "only the batch they belong to");
  assert.equal(screen.queryByText("labels_1.pdf"), null, "folded at first");
  await fireEvent.click(button(words.inputProblems(1, 2)));
  for (const line of [words.inputsMissing(1), "labels_1.pdf", words.inputsChanged(2), "labels_2.pdf", "labels_3.pdf"]) {
    assert.ok(screen.getByText(line), line);
  }
  assert.deepEqual(
    [words.inputProblems(2, 0), words.inputProblems(0, 1), words.inputProblems(1, 2)],
    ["2 input PDFs missing", "1 input PDF changed", "3 input PDFs missing or changed"],
  );
});
