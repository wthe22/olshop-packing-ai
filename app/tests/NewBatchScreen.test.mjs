// @vitest-environment jsdom
// New batch (new-batch.md › Choosing the files, Reading): a file that cannot be read greys *Read
// labels* until it is taken off, and taking one file off takes only what was about it; two files
// with the same orders name each other only while both are listed; the repeats across files stay
// while two copies are still listed, numbered as the list now stands. After a read its questions
// are asked, one at a time; a read with nothing to warn about then opens the plan, and one that
// found something stays on the list until each changed order has its pick.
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
  problem: null,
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
    onResult: () => assert.fail("nothing is picked"),
    onContinue: () => assert.fail("nothing goes on to the plan"),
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

test("a stopped read marks its files, and taking one off keeps every other file's marks", async () => {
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
  let stopped = 0;
  renderScreen({ onStopped: () => (stopped += 1) });

  await fireEvent.click(screen.getByText(texts.newBatch.read));
  await screen.findByText(texts.readProblems.blocked(2));
  assert.equal(stopped, 1, "the shell hears the earlier draft is gone");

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
  });
  inWindow();
  renderScreen({ onStopped: () => {} });
  await fireEvent.click(screen.getByText(texts.newBatch.read));
  await screen.findByText(texts.readProblems.rules.title("parser.toml"));
  assert.ok(screen.getByText(texts.readProblems.rules.line(7), { exact: false }));
  assert.ok(screen.getByText("forms = [", { exact: false }));
});

test("two files with the same orders name each other until one is taken off", async () => {
  useBackend({});
  inWindow();
  const same = (name, other) => ({ path: `C:/labels/${name}`, name, same_orders_as: [other], used_in: [], rows: [] });
  const lastRead = readOf(["a.pdf", "b.pdf", "c.pdf"], {
    report: {
      summary: [{ kind: "same_orders", count: 2, batches: [] }],
      files: [same("b.pdf", "c.pdf"), same("c.pdf", "b.pdf")],
    },
    repeats: [repeated("580000000000000002", [copy(1, 2), copy(2, 3)])],
  });
  renderScreen({ lastRead, draftOpen: true });
  assert.ok(screen.getByText(texts.readProblems.sameOrders([3])));
  assert.ok(screen.getByText(texts.readProblems.sameOrders([2])));
  assert.equal(screen.queryByText(texts.repeats.alsoIn(1, [3])), null, "the mark says it already");
  assert.ok(screen.getByText(texts.report.summary.same_orders(2)), "the Warnings card counts them");

  await removeFile("c.pdf");
  assert.equal(screen.queryByText(texts.readProblems.sameOrders([3])), null, "b holds the same orders as no file listed");
  assert.ok(screen.getByText(texts.newBatch.read), "read again");
});

const copy = (n, file) => ({ copy: n, file, page_start: 1, page_end: 1, courier: "J&T Express", tracking_id: "JY0000001234" });
const repeated = (id, copies, extra = {}) => ({
  order_id: id,
  difference: null,
  copies,
  kept: copies[0].copy,
  picked: false,
  saved: null,
  ...extra,
});
const readOf = (names, extra) => ({
  inputs: names.map(file),
  repeats: [],
  saved_today: [],
  earlier: null,
  logos: [],
  couriers: ["J&T Express", "SiCepat"],
  profiles: [
    { courier: "jnt", courier_name: "J&T Express", name: "Default" },
    { courier: "sicepat", courier_name: "SiCepat", name: "Default" },
  ],
  shops: { accounts: [], shops: [] },
  report: { summary: [], files: [] },
  questions: { order_ids: [], tracking_ids: [], couriers: [] },
  ...extra,
});

test("repeats across files follow their files, and a file chosen twice is marked while both are", async () => {
  useBackend({
    "plugin:dialog|open": () => ["C:/downloads/a again.pdf"],
    check_files: () => [{ ...file("a again.pdf"), path: "C:/downloads/a again.pdf", sha256: "a.pdf" }],
  });
  inWindow();
  // Read from a, b, c: order 1 in a and b, order 2 in b and c, order 3 twice in c.
  const lastRead = readOf(["a.pdf", "b.pdf", "c.pdf"], {
    repeats: [
      repeated("580000000000000001", [copy(1, 1), copy(2, 2)]),
      repeated("580000000000000002", [copy(3, 2), copy(4, 3)]),
      repeated("580000000000000003", [copy(5, 3), copy(6, 3)]),
    ],
  });
  renderScreen({ lastRead, draftOpen: true });
  assert.ok(screen.getByText(texts.repeats.continue));
  const leftOut = screen.getByRole("button", { name: texts.repeats.leftOut(3) });
  const cells = () =>
    [...document.querySelectorAll(".part tbody tr")].map((row) => [...row.querySelectorAll("td")].map((cell) => cell.textContent));
  assert.deepEqual(cells(), [], "folded");
  await fireEvent.click(leftOut);
  assert.deepEqual(
    cells(),
    [
      ["580000000000000001", "b.pdf", "p. 1", "a.pdf", "p. 1"],
      ["580000000000000002", "c.pdf", "p. 1", "b.pdf", "p. 1"],
      ["580000000000000003", "c.pdf", "p. 1", "c.pdf", "p. 1"],
    ],
    "a row a copy: its file by name and pages, and the copy kept, as on the Day screen",
  );
  assert.ok(screen.getByText(texts.repeats.alsoIn(2, [1, 3])), "b's orders are in a and c");

  await fireEvent.click(screen.getByText(texts.newBatch.addFiles));
  const same = texts.readProblems.mark.same_file(1);
  await screen.findByText(same);
  assert.equal(screen.getByRole("button", { name: texts.newBatch.read }).disabled, true);

  await removeFile("a.pdf");
  assert.equal(screen.queryByText(same), null, "a is no longer listed, so the mark is not true");
  await removeFile("a again.pdf");
  assert.equal(screen.queryByText(texts.repeats.continue), null, "the open draft read another list");
  assert.ok(screen.getByText(texts.newBatch.read));
  assert.ok(screen.getByText(texts.repeats.alsoIn(1, [2])), "b, now file 1: order 2 also in c");
  assert.ok(screen.getByText(texts.repeats.alsoIn(2, [1])), "c, now file 2: orders 2 and 3");
});

test("a changed order waits for its pick, and Continue goes on once it has one", async () => {
  const changed = repeated("580000000000000004", [copy(1, 1), copy(2, 2)], { difference: "tracking_id" });
  const lastRead = readOf(["a.pdf", "b.pdf"], { repeats: [changed] });
  const calls = useBackend({
    pick_copy: ({ pick }) => ({ ...lastRead, repeats: [{ ...changed, kept: pick.copy, picked: true }] }),
  });
  inWindow();
  let continued = 0;
  const view = renderScreen({
    files: [file("a.pdf"), file("b.pdf")],
    lastRead,
    draftOpen: true,
    onResult: (result) => view.rerender({ lastRead: result }),
    onContinue: () => (continued += 1),
  });
  assert.ok(screen.getByText(texts.repeats.changedHead));
  assert.ok(screen.getByText(texts.repeats.pickAll));
  const go = screen.getByRole("button", { name: texts.repeats.continue });
  assert.equal(go.disabled, true, "the first copy is not taken for a pick");
  assert.equal(
    screen.getAllByRole("radio").some((radio) => radio.checked),
    false,
    "nothing is picked for the owner",
  );

  await fireEvent.click(screen.getByLabelText(texts.repeats.leaveOut));
  await waitFor(() => assert.equal(screen.getByRole("button", { name: texts.repeats.continue }).disabled, false));
  assert.deepEqual(
    calls.filter((call) => call.command === "pick_copy").map((call) => call.args),
    [{ pick: { order_id: "580000000000000004", copy: null } }],
  );
  assert.equal(screen.queryByText(texts.repeats.pickAll), null);
  await fireEvent.click(screen.getByRole("button", { name: texts.repeats.continue }));
  assert.equal(continued, 1);
});

test("a read stays on the list: a changed order saved today offers Keep, and Check warns", async () => {
  const changed = repeated("580000000000000103", [copy(0, 1)], {
    difference: "courier",
    kept: null,
    saved: { batch: 1, courier: null, tracking_id: "000000000203" },
  });
  const lastRead = readOf(["a.pdf"], { repeats: [changed] });
  const earlier = [{ order_id: "580000000000000104", day: "2026-12-14", batch: 2, difference: null }];
  const calls = useBackend({
    check_earlier: () => ({ ...lastRead, earlier }),
    pick_copy: ({ pick }) => ({ ...lastRead, repeats: [{ ...changed, kept: pick.copy, picked: true }] }),
  });
  inWindow();
  const view = renderScreen({
    files: [file("a.pdf")],
    lastRead,
    draftOpen: true,
    onResult: (result) => view.rerender({ lastRead: result }),
  });
  assert.ok(screen.getByText(texts.repeats.savedIn(1)));
  assert.equal(screen.queryByLabelText(texts.repeats.leaveOut), null, "Keep stands in its place");

  await fireEvent.click(screen.getByLabelText(texts.repeats.keep(1), { exact: false }));
  await waitFor(() => assert.equal(screen.getByRole("button", { name: texts.repeats.continue }).disabled, false));
  assert.deepEqual(calls.find((call) => call.command === "pick_copy").args, {
    pick: { order_id: "580000000000000103", copy: null },
  });

  assert.ok(screen.getByText(texts.repeats.earlierNotChecked));
  await fireEvent.click(screen.getByRole("button", { name: texts.repeats.check }));
  const line = "Mon 14 Dec";
  const fold = await screen.findByRole("button", { name: texts.repeats.earlierFound(1) });
  assert.equal(screen.queryByText(line), null, "folded at first");
  await fireEvent.click(fold);
  assert.ok(screen.getByText(line));
  assert.ok(screen.getByText(texts.repeats.earlierSame));
  assert.equal(screen.queryByRole("button", { name: texts.repeats.check }), null, "checked once per read");
});

test("a read shown again with nothing to settle has Continue ready, and Check finds nothing", async () => {
  useBackend({ check_earlier: () => readOf(["a.pdf"], { earlier: [] }) });
  inWindow();
  const view = renderScreen({
    files: [file("a.pdf")],
    lastRead: readOf(["a.pdf"]),
    draftOpen: true,
    onResult: (result) => view.rerender({ lastRead: result }),
  });
  assert.equal(screen.getByRole("button", { name: texts.repeats.continue }).disabled, false);
  await fireEvent.click(screen.getByRole("button", { name: texts.repeats.check }));
  await screen.findByText(texts.repeats.earlierNone);
});

test("Skip on the shop question goes on, and a read with nothing to warn about opens the plan", async () => {
  const result = readOf(["a.pdf"], {
    shops: { accounts: ["Toko Contoh"], shops: [{ name: "Toko Lain", orders: 1 }] },
  });
  const calls = useBackend({ read_labels: () => result });
  inWindow();
  let planned = null;
  let continued = 0;
  renderScreen({ files: [file("a.pdf")], onPlan: (read) => (planned = read), onContinue: () => (continued += 1) });
  await fireEvent.click(screen.getByRole("button", { name: texts.newBatch.read }));
  await fireEvent.click(await screen.findByRole("button", { name: texts.shops.skip }));
  assert.deepEqual(planned, result);
  assert.equal(continued, 1, "nothing to warn about: straight to the plan");
  assert.equal(screen.queryByText(texts.shops.title), null);
  assert.equal(
    calls.some((call) => call.command === "answer_shop"),
    false,
    "nothing is written into the accounts",
  );
});

test("ticked, the read checks the 7 dates before once its questions are done, then opens the plan", async () => {
  const result = readOf(["a.pdf"]);
  const checked = readOf(["a.pdf"], { earlier: [] });
  const calls = useBackend({ read_labels: () => result, check_earlier: () => checked });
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
  await fireEvent.click(screen.getByRole("button", { name: texts.newBatch.read }));
  await waitFor(() => assert.equal(continued, 1));
  assert.deepEqual(planned, checked, "the plan gets the read with what the check found");
  assert.equal(calls.filter((call) => call.command === "check_earlier").length, 1);
});

test("ticked, a check that fails keeps the read on the list with why", async () => {
  const result = readOf(["a.pdf"]);
  useBackend({
    read_labels: () => result,
    check_earlier: () => {
      throw "A date cannot be read.";
    },
  });
  inWindow();
  const view = renderScreen({
    files: [file("a.pdf")],
    checkBefore: true,
    onPlan: (read) => view.rerender({ lastRead: read, draftOpen: true }),
  });
  await fireEvent.click(screen.getByRole("button", { name: texts.newBatch.read }));
  await screen.findByText("A date cannot be read.");
  assert.ok(screen.getByRole("button", { name: texts.repeats.check }), "to check again");
});

test("New courier on the logo question writes the courier, then names the logo with it", async () => {
  const logo = { hash: "0123456789abcdef", pages: 1, orders: 1, picture: null, page: null, tracking_id: "TG0000001234" };
  const result = readOf(["a.pdf"], {
    logos: [logo],
    couriers: ["J&T Express"],
    courier_codes: ["jnt", "jne"],
    report: { summary: [{ kind: "no_slip", count: 1, batches: [] }], files: [] },
  });
  const named = { ...result, logos: [], couriers: ["J&T Express", "JNE"] };
  const calls = useBackend({
    read_labels: () => result,
    courier_add: ({ edit }) => ({
      couriers: [{ code: "jnt", name: "J&T Express" }, { code: edit.code, name: edit.name }],
      profiles: [
        { name: "Default", courier_code: "jnt", enabled: true },
        { name: "Default", courier_code: edit.code, enabled: true },
      ],
    }),
    answer_logo: () => named,
  });
  inWindow();
  let planned = null;
  renderScreen({ files: [file("a.pdf")], onPlan: (read) => (planned = read) });
  await fireEvent.click(screen.getByRole("button", { name: texts.newBatch.read }));
  await fireEvent.click(await screen.findByRole("button", { name: texts.couriers.newCourier }));
  const [name] = screen.getAllByRole("textbox");
  await fireEvent.input(name, { target: { value: "JNE" } });
  await fireEvent.click(screen.getByRole("button", { name: texts.couriers.add }));
  await waitFor(() => assert.deepEqual(planned, named));
  const sent = calls.filter((call) => ["courier_add", "answer_logo"].includes(call.command));
  assert.deepEqual(
    sent.map((call) => call.command),
    ["courier_add", "answer_logo"],
  );
  assert.deepEqual(sent[0].args.edit, { code: "jne-2", name: "JNE", tracking_id: "TG\\d{10}" }, "an ID no courier has");
  assert.deepEqual(sent[1].args.answer, { kind: "profile", courier: "jne-2", name: "Default" });
});

const at = (input, page) => ({ input, page });

test("a page with no Order ID is asked about; Use sends the ID typed and the next question follows", async () => {
  const pageQuestion = { at: at(0, 2), file: "a.pdf", last: 2, guess: null };
  const courierQuestion = {
    key: "|J&T Express,SiCepat",
    logo: null,
    forms: ["J&T Express", "SiCepat"],
    order_ids: ["580000000000000001"],
    at: at(0, 4),
    file: "a.pdf",
    tracking_id: "000000001234",
  };
  const asking = readOf(["a.pdf"], { questions: { order_ids: [pageQuestion], tracking_ids: [], couriers: [courierQuestion] } });
  const typed = { ...asking, questions: { order_ids: [], tracking_ids: [], couriers: [courierQuestion] } };
  const answered = readOf(["a.pdf"], { report: { summary: [{ kind: "typed", count: 2, batches: [] }], files: [] } });
  const calls = useBackend({
    read_labels: () => asking,
    question_page: () => null,
    give_order_id: () => typed,
    give_courier: () => answered,
  });
  inWindow();
  let planned = null;
  const view = renderScreen({
    files: [file("a.pdf")],
    onPlan: (read) => {
      planned = read;
      view.rerender({ lastRead: read, draftOpen: true });
    },
  });
  await fireEvent.click(screen.getByRole("button", { name: texts.newBatch.read }));
  await screen.findByText(texts.questions.orderId.title);
  await fireEvent.input(screen.getByRole("textbox"), { target: { value: " 580000000000000009 " } });
  await fireEvent.click(screen.getByRole("button", { name: texts.questions.use }));

  await screen.findByText(texts.questions.courier.title(1));
  assert.ok(screen.getByText(texts.questions.courier.clues(null, ["J&T Express", "SiCepat"])));
  await fireEvent.click(screen.getByRole("button", { name: "SiCepat" }));
  await waitFor(() => assert.deepEqual(planned, answered));
  const plain = (value) => JSON.parse(JSON.stringify(value));
  assert.deepEqual(plain(calls.find((call) => call.command === "give_order_id").args), {
    at: at(0, 2),
    orderId: "580000000000000009",
  });
  assert.deepEqual(plain(calls.find((call) => call.command === "give_courier").args), {
    orderIds: ["580000000000000001"],
    courier: "SiCepat",
  });
  assert.ok(screen.getByText(texts.report.summary.typed(2)), "the read found something: it stays on the list");
});

test("Abort on a question discards the read and keeps the files", async () => {
  const asking = readOf(["a.pdf"], {
    questions: {
      order_ids: [],
      tracking_ids: [{ order_id: "580000000000000001", at: at(0, 1), file: "a.pdf", courier: null, guess: null }],
      couriers: [],
    },
  });
  const calls = useBackend({ read_labels: () => asking, question_page: () => null, discard_draft: () => null });
  inWindow();
  let stopped = 0;
  renderScreen({ files: [file("a.pdf")], onStopped: () => (stopped += 1) });
  await fireEvent.click(screen.getByRole("button", { name: texts.newBatch.read }));
  await screen.findByText(texts.questions.trackingId.title("580000000000000001"));
  await fireEvent.click(screen.getByRole("button", { name: texts.questions.abort }));
  await waitFor(() => assert.equal(stopped, 1));
  assert.ok(calls.some((call) => call.command === "discard_draft"));
  assert.equal(screen.queryByText(texts.questions.trackingId.title("580000000000000001")), null);
  assert.ok(screen.getByText("a.pdf"));
});
