// @vitest-environment jsdom
// New batch after a read (new-batch.md › Reading): taking one file off takes only what was about
// it. A stopped read's problems of the other files stay on their rows and in the line under the
// list, and two files with the same orders name each other only while both are listed; the repeats
// across files stay while two copies are still listed, numbered as the list now stands; a line about
// a file chosen twice goes with the listed one. A read with repeats stays on the list until each
// changed order has its pick.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";

const { default: NewBatchScreen } = await import("../src/lib/NewBatchScreen.svelte");
const { texts } = await import("../src/texts.ts");
const { formatShortDay } = await import("../src/dates.ts");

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

test("two files with the same orders name each other until one is taken off", async () => {
  const same = (name, other) => ({ path: `C:/labels/${name}`, pages: [], kind: "same_orders", orders: 12, others: [`C:/labels/${other}`] });
  useBackend({
    read_labels: () => {
      throw { problems: [same("b.pdf", "c.pdf"), same("c.pdf", "b.pdf")] };
    },
  });
  inWindow();
  renderScreen();
  await fireEvent.click(screen.getByText(texts.newBatch.read));
  await screen.findByText(texts.readProblems.sameOrders(12, [3]));
  assert.ok(screen.getByText(texts.readProblems.sameOrders(12, [2])));

  await removeFile("c.pdf");
  assert.equal(screen.queryByText(texts.readProblems.sameOrders(12, [2])), null, "b holds the same orders as no file listed");
  assert.equal(screen.queryByText(texts.readProblems.stopped(1, 1), { exact: false }), null);
  assert.ok(screen.getByText(texts.newBatch.read), "read again");
});

const copy = (n, file) => ({ copy: n, file, page_start: 1, courier: "J&T Express", tracking_id: "JY0000001234" });
const repeated = (id, copies, extra = {}) => ({
  order_id: id,
  difference: null,
  copies,
  kept: copies[0].copy,
  picked: false,
  saved: null,
  ...extra,
});
const readOf = (names, extra) => ({ inputs: names.map(file), repeats: [], saved_today: [], earlier: null, ...extra });

test("repeats across files follow their files, and a file chosen twice is named while both are", async () => {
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
  assert.ok(screen.getByText(texts.repeats.sameLeftOut(3, 3, [[2, 1], [3, 2]])));
  assert.ok(screen.getByText(texts.repeats.alsoIn(2, [1, 3])), "b's orders are in a and c");

  await fireEvent.click(screen.getByText(texts.newBatch.addFiles));
  const same = texts.newBatch.sameFile("a again.pdf", "a.pdf");
  await screen.findByText(same);

  await removeFile("a.pdf");
  assert.equal(screen.queryByText(same), null, "a is no longer listed, so the line is not true");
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

test("a read stays on the list: orders saved today are named, a changed one offers Keep, and Check warns", async () => {
  const changed = repeated("580000000000000103", [copy(0, 1)], {
    difference: "courier",
    kept: null,
    saved: { batch: 1, courier: null, tracking_id: "000000000203" },
  });
  const lastRead = readOf(["a.pdf"], {
    repeats: [changed],
    saved_today: [{ order_id: "580000000000000101", batch: 1 }],
  });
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
  assert.ok(screen.getByText(texts.repeats.savedToday(1)));
  assert.ok(screen.getByText(texts.repeats.savedTodayOrder("580000000000000101", 1)));
  assert.ok(screen.getByText(texts.repeats.savedIn(1)));
  assert.equal(screen.queryByLabelText(texts.repeats.leaveOut), null, "Keep stands in its place");

  await fireEvent.click(screen.getByLabelText(texts.repeats.keep(1), { exact: false }));
  await waitFor(() => assert.equal(screen.getByRole("button", { name: texts.repeats.continue }).disabled, false));
  assert.deepEqual(calls.find((call) => call.command === "pick_copy").args, {
    pick: { order_id: "580000000000000103", copy: null },
  });

  assert.ok(screen.getByText(texts.repeats.earlierNotChecked));
  await fireEvent.click(screen.getByRole("button", { name: texts.repeats.check }));
  const line = texts.repeats.earlierLine("580000000000000104", formatShortDay("2026-12-14"), 2, null);
  await screen.findByText(line);
  assert.equal(screen.queryByRole("button", { name: texts.repeats.check }), null, "checked once per read");
});

test("a read with nothing to settle still stays on the list, Continue ready and nothing found", async () => {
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

test("Skip on the shop question goes on to the plan and writes nothing", async () => {
  const result = readOf(["a.pdf"], {
    logos: [],
    tags: [],
    shops: { accounts: ["Toko Contoh"], shops: [{ name: "Toko Lain", orders: 1 }] },
  });
  const calls = useBackend({ read_labels: () => result });
  inWindow();
  let planned = null;
  renderScreen({ files: [file("a.pdf")], onPlan: (read) => (planned = read) });
  await fireEvent.click(screen.getByRole("button", { name: texts.newBatch.read }));
  await fireEvent.click(await screen.findByRole("button", { name: texts.shops.skip }));
  assert.deepEqual(planned, result);
  assert.equal(screen.queryByText(texts.shops.title), null);
  assert.equal(
    calls.some((call) => call.command === "answer_shop"),
    false,
    "nothing is written into the accounts",
  );
});

test("New courier on the logo question writes the courier, then names the logo with it", async () => {
  const logo = { hash: "0123456789abcdef", pages: 1, orders: 1, picture: null, page: null, tracking_id: "TG0000001234" };
  const result = readOf(["a.pdf"], {
    logos: [logo],
    tags: [],
    couriers: ["J&T Express"],
    shops: { accounts: [], shops: [] },
  });
  const named = { ...result, logos: [], couriers: ["J&T Express", "JNE"] };
  const calls = useBackend({
    read_labels: () => result,
    courier_add: ({ name, trackingId }) => [
      { code: "jnt", name: "J&T Express", tracking_id: "J[XY]\\d{10}", instant_tags: [] },
      { code: "jne", name, tracking_id: trackingId, instant_tags: [] },
    ],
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
  assert.deepEqual(sent[0].args, { name: "JNE", trackingId: "TG\\d{10}" });
  assert.deepEqual(sent[1].args.answer, { kind: "courier", name: "JNE" });
});
