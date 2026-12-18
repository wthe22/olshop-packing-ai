// @vitest-environment jsdom
// The Plan screen drawn and pressed: the batch's header and its groups, each change sent to the
// back end as a plan edit and the plan it answers drawn again, the batch's label order and a
// group's own, the warnings and the copies left out opened by a press, a refused change named, an
// amend's title and *Cancel amend*, and *Save batch* with the check before saving. The back end is
// faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";

const { default: PlanScreen } = await import("../src/lib/PlanScreen.svelte");
const { texts } = await import("../src/texts.ts");

const words = texts.plan;

const row = (index, code, extra = {}) => ({
  kind: "entry",
  index,
  code,
  name: `Group ${code}`,
  condition: `courier is ${code}`,
  orders: 4,
  runs: [{ contents: "Blue cup x1", orders: 4 }],
  pages: 4,
  file_name: `3-${code}`,
  label_order: null,
  skipped: false,
  duplicate_of: null,
  can_move_up: index > 0,
  can_move_down: index === 0,
  ...extra,
});

const legacy = [
  { field: "content_orders", direction: "descending" },
  { field: "order_content", direction: "ascending" },
];

const planView = (rows, extra = {}) => ({
  rows,
  has_duplicate_names: false,
  add_at: rows.length,
  no_groups: false,
  label_order: legacy,
  sort_rule: "Default",
  from_rule: "Default",
  rules: ["Default", "Evening"],
  ...extra,
});

const read = (extra = {}) => ({
  files: 2,
  inputs: [
    { path: "C:/labels/1.pdf", name: "labels_1.pdf", pages: 5, orders: 5, shops: ["Toko Alfa"] },
    { path: "C:/labels/2.pdf", name: "labels_2.pdf", pages: 3, orders: 3, shops: ["Toko Beta", "Toko Gamma"] },
  ],
  shop_orders: [
    { shop: "Toko Alfa", orders: 5 },
    { shop: "Toko Beta", orders: 2 },
    { shop: "Toko Gamma", orders: 1 },
  ],
  pages: 8,
  orders: 8,
  total_orders: 8,
  already_saved: 0,
  report: { summary: [], files: [] },
  questions: { order_ids: [], tracking_ids: [], couriers: [] },
  amend: null,
  couriers: [],
  logos: [],
  shops: { accounts: [], shops: [] },
  repeats: [],
  saved_today: [],
  earlier: null,
  plan: planView([row(0, "SN"), row(1, "JX")]),
  ...extra,
});

// The screen with every callback recorded by its name.
function draw(props = {}) {
  const pressed = [];
  render(PlanScreen, {
    day: "2026-10-07",
    today: "2026-10-07",
    batchNumber: 3,
    read: read(),
    onSaved: (result) => pressed.push(["saved", result.batch]),
    onBack: () => pressed.push(["back"]),
    onEditRule: () => pressed.push(["editRule"]),
    onCancel: () => pressed.push(["cancel"]),
    ...props,
  });
  return pressed;
}

const button = (name) => screen.getByRole("button", { name });

test("the header names the batch and its counts, and the groups are listed in order", () => {
  useBackend({});
  draw();
  assert.ok(screen.getByRole("heading", { name: words.batch(3) }));
  assert.ok(screen.getByText(words.counts(2, 8, 8, 0), { exact: false }));
  assert.deepEqual(
    [words.counts(2, 8, 8, 0), words.counts(2, 8, 8, 3)],
    ["2 files · 8 pages · 8 orders", "2 files · 8 pages · 8 orders · 3 already saved today"],
    "none saved earlier today is left out",
  );
  const codes = [...document.querySelectorAll("tbody .code")].map((cell) => cell.textContent);
  assert.deepEqual(codes, ["SN", "JX"]);
  assert.equal(screen.queryByText(texts.findings.warningsHead), null, "nothing found: no card");
});

test("a move sends its edit and draws the plan the back end answers", async () => {
  const calls = useBackend({ plan: () => planView([row(0, "JX"), row(1, "SN")]) });
  draw();
  await fireEvent.click(screen.getByTitle(words.moveDown));
  await waitFor(() => {
    const codes = [...document.querySelectorAll("tbody .code")].map((cell) => cell.textContent);
    assert.deepEqual(codes, ["JX", "SN"]);
  });
  assert.deepEqual(calls[0], { command: "plan", args: { edits: [{ kind: "move_down", index: 0 }] } });
});

test("Use off skips the group for this batch, and a new file name renames it", async () => {
  const calls = useBackend({ plan: () => planView([row(0, "SN", { skipped: true }), row(1, "JX")]) });
  draw();
  await fireEvent.click(screen.getAllByRole("checkbox")[0]);
  await waitFor(() => assert.ok(screen.getByText(words.skipped)));
  const name = screen.getByDisplayValue("3-JX");
  await fireEvent.change(name, { target: { value: "3-Evening" } });
  assert.deepEqual(
    calls.map((call) => call.args.edits[0]),
    [
      { kind: "set_skipped", index: 0, skipped: true },
      { kind: "rename", index: 1, name: "3-Evening" },
    ],
  );
});

test("a change the back end refuses is named above the table", async () => {
  useBackend({
    plan: () => {
      throw new Error("the name 3-SN is taken");
    },
  });
  draw();
  await fireEvent.click(screen.getByTitle(words.moveDown));
  await waitFor(() => assert.ok(screen.getByText(/the name 3-SN is taken/)));
});

test("another sort rule builds the plan again from it", async () => {
  const calls = useBackend({ choose_rule: () => planView([row(0, "EV")], { sort_rule: "Evening" }) });
  draw();
  await fireEvent.change(screen.getByRole("combobox", { name: new RegExp(words.sortRule) }), {
    target: { value: "Evening" },
  });
  await waitFor(() => assert.ok(screen.getByText("EV")));
  assert.deepEqual(calls[0], { command: "choose_rule", args: { name: "Evening" } });
});

test("a group's ▸ lists its order contents", async () => {
  useBackend({});
  draw();
  assert.equal(screen.queryByText("Blue cup x1"), null);
  await fireEvent.click(screen.getAllByTitle(words.expand)[0]);
  assert.ok(screen.getByText("Blue cup x1"));
});

test("the batch's label order is one line; Change opens it, and its edits and a group's own are sent", async () => {
  // The plan answers with the batch's order and SN's own as the last edits set them.
  let batchOrder = legacy;
  let sn = {};
  const calls = useBackend({
    plan: ({ edits }) => {
      const [edit] = edits;
      if (edit.kind === "set_batch_order") batchOrder = edit.order;
      if (edit.kind === "set_group_order") sn = edit.order ? { label_order: edit.order } : {};
      return planView([row(0, "SN", sn), row(1, "JX")], { label_order: batchOrder });
    },
  });
  draw();
  const order = texts.labelOrder;
  assert.ok(screen.getByText("Orders of the same content High to low, then by Order content A to Z"));
  assert.equal(screen.queryAllByRole("radio").length, 0, "the editor opens at Change");
  await fireEvent.click(button(order.change));
  await fireEvent.click(screen.getByRole("radio", { name: "Low to high" }));
  await waitFor(() =>
    assert.ok(screen.getByText("Orders of the same content Low to high, then by Order content A to Z")),
  );
  await fireEvent.click(button(order.done));
  assert.equal(screen.queryAllByRole("radio").length, 0);

  await fireEvent.click(screen.getAllByTitle(words.expand)[0]);
  await fireEvent.click(screen.getByRole("checkbox", { name: order.ownOrder }));
  await waitFor(() => assert.ok(screen.getByText(order.ownTag)));
  // Its two keys removed: the read order.
  await fireEvent.click(screen.getAllByRole("button", { name: order.removeKey })[1]);
  await waitFor(() => assert.equal(calls.length, 3));
  await fireEvent.click(screen.getAllByRole("button", { name: order.removeKey })[0]);
  await waitFor(() => assert.ok(screen.getByText(order.readLine)));
  await fireEvent.click(screen.getByRole("checkbox", { name: order.ownOrder }));
  await waitFor(() => assert.equal(screen.queryByText(order.ownTag), null));
  const lowToHigh = [
    { field: "content_orders", direction: "ascending" },
    { field: "order_content", direction: "ascending" },
  ];
  assert.deepEqual(
    calls.map((call) => call.args.edits[0]),
    [
      { kind: "set_batch_order", order: lowToHigh },
      { kind: "set_group_order", index: 0, order: lowToHigh },
      { kind: "set_group_order", index: 0, order: lowToHigh.slice(0, 1) },
      { kind: "set_group_order", index: 0, order: [] },
      { kind: "set_group_order", index: 0, order: null },
    ],
  );
});

test("the shops of the batch with their orders, and the input PDFs' fold opening each with no head of its own", async () => {
  useBackend({});
  draw({ read: read({ shop_orders: [...read().shop_orders, { shop: null, orders: 1 }] }) });
  assert.ok(screen.getByText(words.shops(3)));
  assert.ok(screen.getByText("Toko Alfa 5 · Toko Beta 2 · Toko Gamma 1 · No shop name 1"));
  assert.equal(screen.queryByText("labels_1.pdf"), null, "the inputs stay closed at first");
  await fireEvent.click(button(words.inputs(2)));
  assert.equal(document.querySelector(".part .head"), null, "the fold line is the card's head");
  const rows = [...document.querySelectorAll(".part tbody tr")].map((row) =>
    [...row.querySelectorAll("td")].map((cell) => cell.textContent),
  );
  assert.deepEqual(rows, [
    ["labels_1.pdf", "Toko Alfa", "5", "5"],
    ["labels_2.pdf", "Toko Beta, Toko Gamma", "3", "3"],
  ]);
});

test("the problems left are ignored, with no Fix; the warnings are counted, and a row opens its table", async () => {
  useBackend({});
  const report = {
    summary: [
      { kind: "no_tracking_id", count: 1, batches: [] },
      { kind: "no_slip", count: 1, batches: [] },
    ],
    files: [
      {
        path: "C:/labels/1.pdf",
        name: "labels_1.pdf",
        same_orders_as: [],
        used_in: [],
        rows: [
          { pages: [2, 2], order_id: "580000000000000001", what: [{ kind: "no_tracking_id" }] },
          { pages: [3, 3], order_id: "580000000000000002", what: [{ kind: "no_slip" }] },
        ],
      },
    ],
  };
  draw({ read: read({ report }) });
  assert.ok(screen.getByText(texts.findings.ignoredHead));
  assert.ok(screen.getByText(texts.findings.warningsHead));
  assert.equal(screen.queryByRole("button", { name: texts.findings.fix }), null);
  assert.equal(screen.queryByText("580000000000000001"), null, "folded at first");
  await fireEvent.click(button(texts.findings.row.no_tracking_id(1)));
  assert.ok(screen.getByText("580000000000000001"));
});

test("the dates before, last under the groups: not checked, none when nothing was found, else a table that opens", async () => {
  const head = `${texts.repeats.earlierHead}:`;
  draw();
  assert.ok(screen.getByText(head));
  assert.ok(screen.getByText(texts.repeats.earlierNotChecked), "not checked says so, as on the other screens");
  assert.equal(screen.queryByRole("button", { name: texts.repeats.check }), null, "with no Check here");
  const groups = screen.getByRole("table");
  assert.ok(groups.compareDocumentPosition(screen.getByText(head)) & Node.DOCUMENT_POSITION_FOLLOWING, "under the groups");
  assert.ok(
    screen.getByText(head).compareDocumentPosition(button(words.save)) & Node.DOCUMENT_POSITION_FOLLOWING,
    "Save batch after it, in the foot",
  );
  cleanup();
  draw({ read: read({ earlier: [] }) });
  assert.ok(screen.getByText(head));
  assert.ok(screen.getByText(texts.repeats.earlierNone));
  cleanup();
  const found = (day) => ({ order_id: "580000000000000104", day, batch: 2, difference: null });
  draw({ read: read({ earlier: [found("2026-10-05"), found("2026-10-02")] }) });
  assert.equal(screen.queryByText("580000000000000104"), null, "folded at first");
  await fireEvent.click(screen.getByRole("button", { name: texts.repeats.earlierFound(1) }));
  assert.ok(screen.getByText(texts.repeats.earlierAllSame(1)), "the counts on the fold line");
  const cells = [...screen.getAllByRole("row").at(-1).querySelectorAll("td")].map((cell) => cell.textContent);
  assert.deepEqual(
    cells,
    ["⚠580000000000000104", "Fri 2, Mon 5 Oct", texts.repeats.earlierSame],
    "one row for both dates, the same on both: marked",
  );
  cleanup();
  const other = (day) => ({ ...found(day), order_id: "580000000000000105", difference: "courier" });
  draw({ read: read({ earlier: [found("2026-10-05"), found("2026-10-02"), other("2026-10-02"), other("2026-10-05")] }) });
  await fireEvent.click(screen.getByRole("button", { name: texts.repeats.earlierFound(2) }));
  assert.ok(screen.getByText(texts.repeats.earlierEach("Fri 2, Mon 5 Oct"), { exact: false }), "the shared dates said once");
  assert.equal(screen.queryByRole("columnheader", { name: texts.repeats.earlierColumns.savedOn }), null, "no column for them");
  const last = [...screen.getAllByRole("row").at(-1).querySelectorAll("td")].map((cell) => cell.textContent);
  assert.deepEqual(last, ["580000000000000105", texts.repeats.earlierDiffers("courier", texts.repeats.earlierEvery)]);
});

test("the copies left out are a warning under the groups whose row opens a table", async () => {
  const copy = (n, page_start) => ({ copy: n, file: 1, page_start, page_end: page_start, courier: null, tracking_id: null });
  const repeat = {
    order_id: "580000000000000102",
    difference: null,
    copies: [copy(1, 2), copy(2, 4)],
    kept: 1,
    picked: false,
    saved: null,
  };
  const other = { ...repeat, order_id: "580000000000000099", copies: [copy(1, 1), copy(2, 3)] };
  const report = { summary: [{ kind: "repeats", count: 2, batches: [] }], files: [] };
  draw({ read: read({ repeats: [repeat, other], report }) });
  const fold = button(texts.findings.row.repeats(2));
  assert.equal(screen.queryByText("p. 4", { exact: false }), null, "folded at first");
  const groups = screen.getAllByRole("table")[0];
  assert.ok(groups.compareDocumentPosition(fold) & Node.DOCUMENT_POSITION_FOLLOWING, "under the groups");
  assert.ok(
    fold.compareDocumentPosition(screen.getByText(`${texts.repeats.earlierHead}:`)) & Node.DOCUMENT_POSITION_FOLLOWING,
    "over the dates before",
  );
  await fireEvent.click(fold);
  const cells = screen
    .getAllByRole("row")
    .slice(-2)
    .map((row) => [...row.querySelectorAll("td")].map((cell) => cell.textContent));
  assert.deepEqual(
    cells,
    [
      ["580000000000000099", "labels_1.pdf", "p. 3", "labels_1.pdf", "p. 1"],
      ["580000000000000102", "labels_1.pdf", "p. 4", "labels_1.pdf", "p. 2"],
    ],
    "by Order ID, each page in a column of its own",
  );
});

test("Back, Edit sort rule and an amend's Cancel amend are handed to the shell", async () => {
  useBackend({});
  const pressed = draw({ read: read({ amend: 2 }) });
  assert.ok(screen.getByRole("heading", { name: words.amendTitle(2) }));
  await fireEvent.click(button(words.back));
  await fireEvent.click(button(words.editRule));
  await fireEvent.click(button(words.cancelAmend));
  assert.deepEqual(pressed, [["back"], ["editRule"], ["cancel"]]);
});

test("a new batch has no Cancel amend", () => {
  useBackend({});
  draw();
  assert.equal(screen.queryByRole("button", { name: words.cancelAmend }), null);
});

test("two PDFs of the same name keep Save batch off", () => {
  useBackend({});
  draw({
    read: read({
      plan: planView([row(0, "SN"), row(1, "JX", { duplicate_of: "SN" })], { has_duplicate_names: true }),
    }),
  });
  assert.ok(screen.getByText(words.duplicate("SN")));
  assert.equal(button(words.save).disabled, true);
});

test("Save batch saves and hands the result to the shell", async () => {
  const saved = { batch: 3, pdfs: 2, saved: true, errors: [], warnings: [], after_save: [] };
  const calls = useBackend({ save_batch: () => saved });
  const pressed = draw();
  await fireEvent.click(button(words.save));
  await waitFor(() => assert.deepEqual(pressed, [["saved", 3]]));
  assert.deepEqual(calls.find((call) => call.command === "save_batch").args, { saveAnyway: false });
});

test("the check before saving stops the save and shows its findings; Save anyway saves", async () => {
  let anyway = false;
  useBackend({
    save_batch: ({ saveAnyway }) => {
      anyway = saveAnyway;
      return saveAnyway
        ? { batch: 3, pdfs: 2, saved: true, errors: [], warnings: [], after_save: [] }
        : { batch: 3, pdfs: 2, saved: false, errors: ["3-SN.pdf has a page too few"], warnings: [], after_save: [] };
    },
  });
  const pressed = draw();
  await fireEvent.click(button(words.save));
  await waitFor(() => assert.ok(screen.getByText("3-SN.pdf has a page too few")));
  assert.deepEqual(pressed, []);
  await fireEvent.click(button(words.saveAnyway));
  await waitFor(() => assert.deepEqual(pressed, [["saved", 3]]));
  assert.equal(anyway, true);
});

test("a save that fails names why under the buttons", async () => {
  useBackend({
    save_batch: () => {
      throw new Error("the date folder cannot be written");
    },
  });
  draw();
  await fireEvent.click(button(words.save));
  await waitFor(() => assert.ok(screen.getByText(/the date folder cannot be written/)));
});
