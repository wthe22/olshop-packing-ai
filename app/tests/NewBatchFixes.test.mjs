// @vitest-environment jsdom
// A problem's Fix on New batch (new-batch.md › After the read): its questions one at a time, *Skip*
// to the next and *Close* or Esc to end; an answer goes into the batch at once, but the list waits for
// *Read labels* and the line counts what was fixed; a finding all fixed is struck.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";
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
  texts,
  troubled,
} from "./newBatchSetup.mjs";

test("Fix asks each page with no Order ID in turn; the list waits for Read labels and the line counts the fix", async () => {
  const typed = {
    ...troubled,
    report: {
      summary: [line("no_order_id", 1), line("no_slip", 1)],
      files: troubled.report.files.map((one) => (one.name === "b.pdf" ? fileReport("b.pdf", [noOrderId(5)]) : one)),
    },
    questions: { order_ids: [pageQuestion(5)], tracking_ids: [], couriers: [] },
  };
  const calls = useBackend({ question_page: () => null, give_order_id: () => typed });
  inWindow();
  renderScreen({ lastRead: troubled, draftOpen: true });
  await press(found.fix);
  await screen.findByText(texts.questions.orderId.title);
  assert.ok(screen.getByText(found.step(1, 2)));
  await fireEvent.input(screen.getByRole("textbox"), { target: { value: " 580000000000000009 " } });
  await press(texts.questions.use);

  await screen.findByText(found.step(2, 2));
  assert.deepEqual(JSON.parse(JSON.stringify(calls.find((call) => call.command === "give_order_id").args)), {
    at: at(1, 2),
    orderId: "580000000000000009",
  });
  await press(found.close);
  await waitFor(() => assert.equal(screen.queryByText(texts.questions.orderId.title), null));
  assert.ok(screen.getByText(found.fixed(1)));
  const words = found.finding({ kind: "no_order_id", count: 2, batches: [], left: [] });
  assert.ok(screen.getByRole("button", { name: words }), "the line still counts the read");
  assert.deepEqual(marksOf("b.pdf"), ["P1"], "half of it fixed: not solved");
  assert.equal(screen.getByRole("button", { name: found.fix }).disabled, false, "one page is still to answer");
});

test("Skip shows the next question and the last one ends the fix; Esc ends it too", async () => {
  useBackend({ question_page: () => null });
  inWindow();
  renderScreen({ lastRead: troubled, draftOpen: true });
  await press(found.fix);
  await screen.findByText(found.step(1, 2));
  await press(texts.questions.skip);
  await screen.findByText(found.step(2, 2));
  await press(texts.questions.skip);
  await waitFor(() => assert.equal(screen.queryByText(texts.questions.orderId.title), null));

  await press(found.fix);
  await screen.findByText(texts.questions.orderId.title);
  await fireEvent.keyDown(window, { key: "Escape" });
  await waitFor(() => assert.equal(screen.queryByText(texts.questions.orderId.title), null));
  assert.equal(screen.queryByText(found.fixed(1)), null, "nothing was answered");
});

test("Fix on an unknown logo: New courier writes the courier, then names the logo with it", async () => {
  const logo = { hash: "0123456789abcdef", pages: 1, orders: 1, picture: null, page: null, tracking_id: "TG0000001234", files: [0] };
  const lastRead = readOf(["a.pdf"], {
    logos: [logo],
    couriers: ["J&T Express"],
    courier_codes: ["jnt", "jne"],
    report: { summary: [line("unknown_logo", 1)], files: [fileReport("a.pdf", [reportRow(1, "580000000000000001", { kind: "unknown_logo" })])] },
  });
  const named = { ...lastRead, logos: [], couriers: ["J&T Express", "JNE"], report: { summary: [], files: [fileReport("a.pdf")] } };
  const calls = useBackend({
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
  renderScreen({ files: [file("a.pdf")], lastRead, draftOpen: true });
  await press(found.fix);
  assert.ok(await screen.findByText(found.logoStep(1, 1), { exact: false }));
  await press(texts.couriers.newCourier);
  const [name] = screen.getAllByRole("textbox");
  await fireEvent.input(name, { target: { value: "JNE" } });
  await press(texts.couriers.add);
  await screen.findByText(found.fixed(1));
  const sent = calls.filter((call) => ["courier_add", "answer_logo"].includes(call.command));
  assert.deepEqual(sent.map((call) => call.command), ["courier_add", "answer_logo"]);
  assert.deepEqual(sent[0].args.edit, { code: "jne-2", name: "JNE", tracking_id: "TG\\d{10}" }, "an ID no courier has");
  assert.deepEqual(sent[1].args.answer, { kind: "profile", courier: "jne-2", name: "Default" });
  assert.equal(screen.queryByText(texts.logo.title), null, "the last logo ends the fix");
  assert.equal(screen.queryByRole("button", { name: found.fix }), null, "all of it fixed: solved, read again");
  assert.deepEqual(marksOf("a.pdf"), ["P1 struck"]);
});

test("Fix on changed orders opens the pick; a pick is sent at once and waits for Read labels", async () => {
  const changed = repeated("580000000000000004", [copy(1, 1), copy(2, 2)], { difference: "tracking_id" });
  const lastRead = readOf(["a.pdf", "b.pdf"], {
    repeats: [changed],
    report: {
      summary: [line("differs", 1)],
      files: [fileReport("a.pdf", [reportRow(1, "580000000000000004", { kind: "differs" })]), fileReport("b.pdf")],
    },
  });
  const picked = { ...lastRead, repeats: [{ ...changed, kept: null, picked: true }], report: { summary: [], files: [] } };
  let refuse = true;
  const calls = useBackend({
    pick_copy: () => {
      if (refuse) throw "The date could not be read.";
      return picked;
    },
  });
  inWindow();
  renderScreen({ files: [file("a.pdf"), file("b.pdf")], lastRead, draftOpen: true });
  await press(found.fix);
  await screen.findByText(found.picksTitle(1));
  await fireEvent.click(screen.getByLabelText(texts.repeats.leaveOut));
  await screen.findByText("The date could not be read.");
  refuse = false;
  assert.equal(
    screen.getAllByRole("radio").some((radio) => radio.checked),
    false,
    "nothing is picked for the owner",
  );
  await fireEvent.click(screen.getByLabelText(texts.repeats.leaveOut));
  await waitFor(() => assert.equal(screen.getByLabelText(texts.repeats.leaveOut).checked, true));
  assert.deepEqual(calls.find((call) => call.command === "pick_copy").args, {
    pick: { order_id: "580000000000000004", copy: null },
  });
  await press(found.close);
  await screen.findByText(found.fixed(1));
});

test("after × the pick names each copy's file by the list's number, which the batch now counts afresh", async () => {
  const changed = (files) => repeated("580000000000000004", [copy(1, files[0]), copy(2, files[1])], { difference: "tracking_id" });
  const report = (names) => ({
    summary: [line("differs", 1)],
    files: names.map((name) => fileReport(name, name === "a.pdf" ? [] : [reportRow(1, "580000000000000004", { kind: "differs" })])),
  });
  const lastRead = readOf(["a.pdf", "b.pdf", "c.pdf"], { repeats: [changed([2, 3])], report: report(["a.pdf", "b.pdf", "c.pdf"]) });
  const withoutA = readOf(["b.pdf", "c.pdf"], { repeats: [changed([1, 2])], report: report(["b.pdf", "c.pdf"]) });
  useBackend({ take_off_file: () => withoutA });
  inWindow();
  renderScreen({ lastRead, draftOpen: true });
  await removeFile("a.pdf");
  await waitFor(() => assert.equal(screen.getByRole("button", { name: found.fix }).disabled, false));
  await press(found.fix);
  await screen.findByText(found.picksTitle(1));
  assert.ok(screen.getByText(texts.repeats.copy(2, 1)), "b.pdf is still file 2 on the list");
  assert.ok(screen.getByText(texts.repeats.copy(3, 1)));
});

test("the shops with no account: Save is grey and says what is missing until each row has a shop and an account", async () => {
  const lastRead = readOf(["a.pdf"], {
    report: { summary: [line("no_account", 1)], files: [fileReport("a.pdf", [reportRow(1, "580000000000000001", { kind: "no_account" })])] },
    shops: { accounts: ["Toko Alfa"], shops: [{ name: "Toko Beta", orders: 1, files: [0], at: at(0, 1) }] },
  });
  useBackend({ question_page: () => null });
  inWindow();
  renderScreen({ files: [file("a.pdf")], lastRead, draftOpen: true });
  await press(found.fix);
  await screen.findByText(texts.shops.title(1));
  const save = screen.getByRole("button", { name: texts.shops.save });
  assert.deepEqual([save.disabled, save.title], [true, texts.shops.saveWaits]);
  await fireEvent.change(screen.getByRole("combobox"), { target: { value: "listed:Toko Alfa" } });
  assert.deepEqual([save.disabled, save.title], [false, ""]);
});

test("Fix fixes its own finding only: the pages of another file are not asked", async () => {
  const ask = (input, page) => ({ at: at(input, page), file: input === 0 ? "a.pdf" : "b.pdf", last: page, guess: null });
  const lastRead = readOf(["a.pdf", "b.pdf"], {
    report: {
      summary: [line("no_order_id", 3)],
      files: [fileReport("a.pdf", [noOrderId(1)]), fileReport("b.pdf", [noOrderId(2), noOrderId(5)])],
    },
    questions: { order_ids: [ask(0, 1), ask(1, 2), ask(1, 5)], tracking_ids: [], couriers: [] },
  });
  useBackend({ question_page: () => null });
  inWindow();
  renderScreen({ files: [file("a.pdf"), file("b.pdf")], lastRead, draftOpen: true });
  assert.deepEqual([marksOf("a.pdf"), marksOf("b.pdf")], [["P1"], ["P2"]], "one finding a file");
  const fixes = screen.getAllByRole("button", { name: found.fix });
  await fireEvent.click(fixes[1]);
  await screen.findByText(found.step(1, 2), { exact: false });
  assert.equal(screen.queryByText(found.step(1, 3), { exact: false }), null, "P1's page is not P2's");
});
