// @vitest-environment jsdom
// A problem's Fix on New batch (new-batch.md › After the read): its questions one at a time, *Skip*
// to the next and *Close* or Esc to end; an answer goes into the batch at once, but the list waits for
// *Read labels* and the row counts what was fixed.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";
import { at, copy, file, fileReport, found, inWindow, line, order, pageQuestion, press, readOf, renderScreen, repeated, statusOf, texts, troubled } from "./newBatchSetup.mjs";

test("Fix asks each page with no Order ID in turn; the list waits for Read labels and the row counts the fix", async () => {
  const typed = {
    ...troubled,
    report: { ...troubled.report, summary: [line("no_order_id", 1), line("no_slip", 1)] },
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
  assert.ok(screen.getByText(found.fixed(1)), "1 fixed: read again");
  assert.ok(screen.getByRole("button", { name: found.row.no_order_id(2) }), "the row still counts the read");
  assert.equal(statusOf("b.pdf"), found.problems(2));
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
  const logo = { hash: "0123456789abcdef", pages: 1, orders: 1, picture: null, page: null, tracking_id: "TG0000001234" };
  const lastRead = readOf(["a.pdf"], {
    logos: [logo],
    couriers: ["J&T Express"],
    courier_codes: ["jnt", "jne"],
    report: { summary: [line("unknown_logo", 1)], files: [fileReport("a.pdf", [order("580000000000000001", 1, { kind: "unknown_logo" })])] },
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
  assert.equal(screen.getByRole("button", { name: found.fix }).disabled, true, "nothing left to ask: read again");
});

test("Fix on changed orders opens the pick; a pick is sent at once and waits for Read labels", async () => {
  const changed = repeated("580000000000000004", [copy(1, 1), copy(2, 2)], { difference: "tracking_id" });
  const lastRead = readOf(["a.pdf", "b.pdf"], {
    repeats: [changed],
    report: {
      summary: [line("differs", 1)],
      files: [fileReport("a.pdf", [order("580000000000000004", 1, { kind: "differs" })]), fileReport("b.pdf")],
    },
  });
  const picked = { ...lastRead, repeats: [{ ...changed, kept: null, picked: true }], report: { summary: [], files: [] } };
  const calls = useBackend({ pick_copy: () => picked });
  inWindow();
  renderScreen({ files: [file("a.pdf"), file("b.pdf")], lastRead, draftOpen: true });
  await press(found.fix);
  await screen.findByText(found.picksTitle(1));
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
