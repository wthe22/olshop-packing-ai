// @vitest-environment jsdom
// *Try disabled* on a Fix's questions (new-batch.md › Try disabled): shown only while a label profile
// is off, on the logo, courier and tracking-ID questions, never the Order ID one. None fitting says so
// under the answers and greys the button; those that fit take the answers' place, each with **Use** (this batch only) and
// **Enable**, and **Back** returns to the answers. Use and Enable answer the question.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";

const { default: FixDialog } = await import("../src/lib/FixDialog.svelte");
const { texts } = await import("../src/texts.ts");

const words = texts.questions.disabled;
const at = (input, page) => ({ input, page });

const courierQuestion = {
  key: "|",
  logos: [],
  forms: [],
  order_ids: ["580000000000000001", "580000000000000002"],
  at: at(0, 1),
  file: "a.pdf",
  tracking_id: null,
};
const trackingQuestion = { order_id: "580000000000000003", at: at(0, 3), file: "a.pdf", courier: null, guess: null };
const orderIdQuestion = { at: at(0, 5), file: "a.pdf", last: 5, guess: null };
const logo = { hash: "0123456789abcdef", pages: 1, orders: 1, picture: null, page: null, tracking_id: null, files: [0] };

const readOf = (extra) => ({
  logos: [],
  couriers: ["J&T Express", "SPX"],
  profiles: [{ courier: "jnt", courier_name: "J&T Express", name: "Default" }],
  any_disabled: true,
  shops: { accounts: [], shops: [] },
  questions: { order_ids: [], tracking_ids: [], couriers: [] },
  ...extra,
});
const asking = (questions) => readOf({ questions: { order_ids: [], tracking_ids: [], couriers: [], ...questions } });
const fit = (orders, asked, tracking_id = null) => ({
  courier: "spx",
  courier_name: "SPX",
  name: "Unsure",
  orders,
  asked,
  tracking_id,
});

// The Fix of a problem of `kind` in the first file, opened on `result`: the reads its answers came back with.
function draw(result, kind) {
  const done = [];
  render(FixDialog, { scope: { kind, files: [0], orders: [] }, result, fileNumber: (file) => file, onResult: (read) => done.push(read), onClose: () => {} });
  return done;
}

const press = (name) => fireEvent.click(screen.getByRole("button", { name }));

test("with every profile on, no question offers to try; the Order ID question never does", async () => {
  useBackend({ question_page: () => null });
  draw({ ...asking({ couriers: [courierQuestion] }), any_disabled: false }, "courier_unknown");
  await screen.findByText(texts.questions.courier.title(2));
  assert.equal(screen.queryByRole("button", { name: words.button }), null);
  cleanup();

  draw(asking({ order_ids: [orderIdQuestion] }), "no_order_id");
  await screen.findByText(texts.questions.orderId.title);
  assert.equal(screen.queryByRole("button", { name: words.button }), null);
  cleanup();

  draw(asking({ tracking_ids: [trackingQuestion] }), "no_tracking_id");
  await screen.findByText(texts.questions.trackingId.title("580000000000000003"));
  assert.equal(screen.getByRole("button", { name: words.button }).title, words.title);
  cleanup();
});

test("a courier question tries the profiles that are off: none, then one that fits; Back, then Use", async () => {
  useBackend({ question_page: () => null, try_disabled: () => [] });
  draw(asking({ couriers: [courierQuestion] }), "courier_unknown");
  await screen.findByText(texts.questions.courier.title(2));
  await press(words.button);
  await screen.findByText(words.none);
  assert.ok(screen.getByText(texts.questions.thisBatch), "the line of the answers stays");
  const tried = screen.getByRole("button", { name: words.button });
  assert.equal(tried.disabled, true, "nothing more to try");
  assert.equal(tried.title, words.none);
  assert.ok(screen.getByRole("button", { name: "SPX" }), "the answers stay");
  cleanup();

  const found = [fit(2, 2)];
  const answered = readOf({ any_disabled: true });
  const calls = useBackend({
    question_page: () => null,
    try_disabled: () => found,
    use_disabled: () => answered,
  });
  const done = draw(asking({ couriers: [courierQuestion] }), "courier_unknown");
  await screen.findByText(texts.questions.courier.title(2));
  await press(words.button);
  await screen.findByText(words.fits(2, 2));
  assert.equal(words.fits(2, 2), "fits these 2 orders.");
  assert.ok(screen.getByText(texts.parseRules.profileTitle("SPX", "Unsure")));
  assert.equal(screen.queryByRole("button", { name: "SPX" }), null, "in the answers' place");
  assert.ok(screen.getByText(words.hint));
  assert.equal(screen.getAllByRole("button", { name: texts.questions.back }).length, 1, "beside Use and Enable");
  await press(texts.questions.back);
  assert.ok(screen.getByRole("button", { name: "SPX" }), "Back: the answers again");

  await press(words.button);
  await fireEvent.click(await screen.findByRole("button", { name: texts.questions.use }));
  await waitFor(() => assert.deepEqual(done, [answered]));
  const plain = (value) => JSON.parse(JSON.stringify(value));
  const asked = { kind: "orders", order_ids: courierQuestion.order_ids };
  assert.deepEqual(plain(calls.find((call) => call.command === "try_disabled").args), { asked });
  assert.deepEqual(plain(calls.find((call) => call.command === "use_disabled").args), {
    asked,
    courier: "spx",
    name: "Unsure",
  });
  cleanup();
});

test("the logo prompt tries them too; Enable switches the profile on and the logo is answered", async () => {
  const enabled = readOf({ any_disabled: false });
  const calls = useBackend({
    try_disabled: () => [fit(1, 1, "SPXID000000001"), { ...fit(1, 1), courier_name: "J&T Express", courier: "jnt" }],
    enable_disabled: () => enabled,
  });
  const done = draw(readOf({ logos: [logo] }), "unknown_logo");
  await screen.findByText(texts.logo.title);
  await press(words.button);
  await screen.findByText(words.reads("SPXID000000001"));
  assert.equal(screen.getAllByRole("button", { name: words.enable }).length, 2, "a row each");
  assert.equal(screen.getAllByText(words.fits(1, 1)).length, 2);
  assert.ok(screen.getByRole("button", { name: texts.questions.back }), "Back after the rows");
  await fireEvent.click(screen.getAllByRole("button", { name: words.enable })[0]);
  await waitFor(() => assert.deepEqual(done, [enabled]));
  assert.deepEqual(JSON.parse(JSON.stringify(calls.find((call) => call.command === "enable_disabled").args)), {
    courier: "spx",
    name: "Unsure",
  });
  assert.deepEqual(calls.find((call) => call.command === "try_disabled").args.asked, { kind: "logo", hash: logo.hash });
  cleanup();
});
