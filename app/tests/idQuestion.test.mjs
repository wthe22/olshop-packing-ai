// @vitest-environment jsdom

// The tracking-ID and Order ID questions' form (new-batch.md › The read questions): **Add pattern** and
// **Change pattern** draft from the ID in the box, which starts on the page's guess but is what the owner
// typed, and the line under the form says whether that ID fits. A courier's form the ID does not fit
// is kept, the draft added beside it, so its other IDs still fit. **Text before** sends the words the ID
// is printed after, empty for anywhere.
//
// Run in `app/`: `npm test`.

import { test, afterEach } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";

import { texts } from "../src/texts.ts";

const { default: IdQuestion } = await import("../src/lib/IdQuestion.svelte");

const words = texts.questions;
const at = { input: 0, page: 1 };

function draw(question, onForm = async () => null) {
  useBackend({ question_page: () => null });
  render(IdQuestion, {
    question,
    busy: false,
    error: null,
    onUse: () => {},
    onForm,
    onNewCourier: async () => null,
    step: "1 of 1",
    onSkip: () => {},
    onClose: () => {},
  });
}

const tracking = (courier, guess) => ({
  kind: "tracking_id",
  key: "t",
  asked: { order_id: "580000000000000001", at, file: "a.pdf", courier, guess },
});

const box = () => screen.getByRole("textbox");
// The form's own boxes, once it is open.
const formBox = () => screen.getByRole("textbox", { name: words.form.field });
const textBefore = () => screen.getByRole("textbox", { name: texts.parseRules.textBefore });

afterEach(cleanup);

// A text as the screen queries read it: Testing Library makes every run of spaces, no-break ones too,
// one plain space.
const plain = (text) => text.replace(/\s+/g, " ");

test("Change pattern keeps the courier's form and adds a draft of the ID typed when it does not fit", async () => {
  draw(tracking({ code: "instant", name: "Instant", form: "[A-Z]{2}\\d{4}", profile: "Default", new_profile: false }, "6280000000000"));
  await fireEvent.input(box(), { target: { value: "00TA" } });
  await fireEvent.click(screen.getByRole("button", { name: words.changeForm }));
  assert.equal(formBox().value, "[A-Z]{2}\\d{4}|\\d{2}[A-Z]{2}");
  assert.ok(screen.getByText(words.form.fits("00TA")), "the line checks the ID typed, not the guess");
  assert.ok(screen.getByText(plain(words.trackingId.courierForm("Instant", "Default", false))), "the profile it changes named");
});

test("Change pattern for a courier with no profile on names the profile it makes", async () => {
  draw(tracking({ code: "kilat", name: "Kurir Kilat", form: null, profile: "Default 2", new_profile: true }, "KK00001234"));
  await fireEvent.click(screen.getByRole("button", { name: words.changeForm }));
  assert.ok(screen.getByText(plain(words.trackingId.courierForm("Kurir Kilat", "Default 2", true))));
  assert.match(words.trackingId.courierForm("Kurir Kilat", "Default 2", true), /^Save writes it into Parse rules, in a new label profile: Kurir\u00a0Kilat\u00a0·\u00a0Default\u00a02\.$/);
});

test("Change pattern opens the courier's form as it is when the ID typed fits it", async () => {
  draw(tracking({ code: "jnt", name: "J&T Express", form: "JY\\d{10}", profile: "Default", new_profile: false }, "JY0000001234"));
  await fireEvent.click(screen.getByRole("button", { name: words.changeForm }));
  assert.equal(formBox().value, "JY\\d{10}");
  assert.ok(screen.getByText(words.form.fits("JY0000001234")));
});

test("Add pattern drafts from the Order ID typed, not from the page's guess", async () => {
  draw({ kind: "order_id", key: "o", asked: { at, file: "a.pdf", last: 1, guess: "SPXID00000000001A" } });
  await fireEvent.input(box(), { target: { value: "260000ABCD1EFG" } });
  await fireEvent.click(screen.getByRole("button", { name: words.addForm }));
  assert.equal(formBox().value, "\\d{6}[0-9A-Z]{8}");
  assert.ok(screen.getByText(words.form.fits("260000ABCD1EFG")));
});

test("Use and Save say what to type while their box is empty; a pattern that is no regex is said under its box", async () => {
  const title = (name) => screen.getByRole("button", { name }).title;
  draw(tracking(null, "JY0000001234"));
  assert.equal(title(words.use), "");
  await fireEvent.input(box(), { target: { value: " " } });
  assert.equal(title(words.use), words.trackingId.typeFirst);
  cleanup();

  draw({ kind: "order_id", key: "o", asked: { at, file: "a.pdf", last: 1, guess: null } });
  assert.equal(title(words.use), words.orderId.typeFirst);
  await fireEvent.click(screen.getByRole("button", { name: words.addForm }));
  assert.equal(title(words.save), words.form.typeFirst);
  await fireEvent.input(formBox(), { target: { value: "\\d{10" } });
  assert.equal(title(words.save), "");
  assert.ok(screen.getByText(words.form.notRegex));
});

test("Text before starts empty, read anywhere, and is sent with the form", async () => {
  const saved = [];
  draw({ kind: "order_id", key: "o", asked: { at, file: "a.pdf", last: 1, guess: "260000ABCD1EFG" } }, async (caption, form) => {
    saved.push([caption, form]);
    return null;
  });
  await fireEvent.click(screen.getByRole("button", { name: words.addForm }));
  assert.equal(textBefore().value, "");
  assert.equal(textBefore().placeholder, texts.parseRules.anywhere);
  assert.ok(screen.getByText(words.orderId.formSaved), "where Save writes it");
  await fireEvent.input(textBefore(), { target: { value: " No. Pesanan " } });
  await fireEvent.click(screen.getByRole("button", { name: words.save }));
  assert.deepEqual(saved, [["No. Pesanan", "\\d{6}[0-9A-Z]{8}"]]);
});

test("a form Save refuses says why until either box is changed", async () => {
  draw({ kind: "order_id", key: "o", asked: { at, file: "a.pdf", last: 1, guess: "260000ABCD1EFG" } }, async () => "Not on this label.");
  await fireEvent.click(screen.getByRole("button", { name: words.addForm }));
  await fireEvent.input(textBefore(), { target: { value: "No. Pesanan" } });
  await fireEvent.click(screen.getByRole("button", { name: words.save }));
  assert.ok(await screen.findByText("Not on this label."));
  await fireEvent.input(textBefore(), { target: { value: "Order ID" } });
  assert.equal(screen.queryByText("Not on this label."), null, "cleared on a change");
});
