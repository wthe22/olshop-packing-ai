// @vitest-environment jsdom

// The tracking-ID and Order ID questions' form (new-batch.md › The read questions): **Add form** and
// **Change form** draft from the ID in the box, which starts on the page's guess but is what the owner
// typed, and the line under the form says whether that ID fits. A courier's form the ID does not fit
// is kept, the draft added beside it, so its other IDs still fit.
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

function draw(question) {
  useBackend({ question_page: () => null });
  render(IdQuestion, {
    question,
    busy: false,
    error: null,
    onUse: () => {},
    onForm: async () => null,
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

afterEach(cleanup);

test("Change form keeps the courier's form and adds a draft of the ID typed when it does not fit", async () => {
  draw(tracking({ code: "instant", name: "Instant", form: "[A-Z]{2}\\d{4}" }, "6280000000000"));
  await fireEvent.input(box(), { target: { value: "00TA" } });
  await fireEvent.click(screen.getByRole("button", { name: words.changeForm }));
  assert.equal(box().value, "[A-Z]{2}\\d{4}|\\d{2}[A-Z]{2}");
  assert.ok(screen.getByText(words.form.fits("00TA")), "the line checks the ID typed, not the guess");
});

test("Change form opens the courier's form as it is when the ID typed fits it", async () => {
  draw(tracking({ code: "jnt", name: "J&T Express", form: "JY\\d{10}" }, "JY0000001234"));
  await fireEvent.click(screen.getByRole("button", { name: words.changeForm }));
  assert.equal(box().value, "JY\\d{10}");
  assert.ok(screen.getByText(words.form.fits("JY0000001234")));
});

test("Add form drafts from the Order ID typed, not from the page's guess", async () => {
  draw({ kind: "order_id", key: "o", asked: { at, file: "a.pdf", last: 1, guess: "SPXID00000000001A" } });
  await fireEvent.input(box(), { target: { value: "260000ABCD1EFG" } });
  await fireEvent.click(screen.getByRole("button", { name: words.addForm }));
  assert.equal(box().value, "\\d{6}[0-9A-Z]{8}");
  assert.ok(screen.getByText(words.form.fits("260000ABCD1EFG")));
});
