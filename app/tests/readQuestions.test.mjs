// The questions after a read: order IDs, then tracking IDs, then couriers; an answer's read asks
// again what it still holds; Skip passes over one question, Skip all the rest of its kind.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { ReadQuestions, needsQuestions, questionsOf } = await import("../src/lib/readQuestions.ts");

const at = (input, page) => ({ input, page });
const orderId = (page) => ({ at: at(0, page), file: "a.pdf", last: page, guess: null });
const trackingId = (order) => ({ order_id: order, at: at(0, 4), file: "a.pdf", courier: null, guess: null });
const courier = (key) => ({
  key,
  logo: null,
  forms: ["J&T Express", "SiCepat"],
  order_ids: ["580000000000000001"],
  at: at(0, 6),
  file: "a.pdf",
  tracking_id: "000000001234",
});
const read = (order_ids = [], tracking_ids = [], couriers = []) => ({ questions: { order_ids, tracking_ids, couriers } });

test("the questions come in order: order IDs, tracking IDs, couriers", () => {
  const all = read([orderId(2)], [trackingId("580000000000000002")], [courier("|J&T Express,SiCepat")]);
  assert.deepEqual(
    questionsOf(all).map((question) => [question.kind, question.key]),
    [["order_id", "0:2"], ["tracking_id", "580000000000000002"], ["courier", "|J&T Express,SiCepat"]],
  );
  assert.equal(needsQuestions(all), true);
  assert.equal(needsQuestions(read()), false);
});

test("an answer's read asks what it still holds; Skip passes over one, Skip all the rest of its kind", () => {
  const flow = new ReadQuestions(read([orderId(2), orderId(5)], [trackingId("580000000000000002")]));
  assert.equal(flow.current.key, "0:2");
  flow.answered(read([orderId(5)], [trackingId("580000000000000002")]));
  assert.equal(flow.current.key, "0:5", "the answered page is gone");
  flow.skip();
  assert.equal(flow.current.kind, "tracking_id");
  flow.answered(read([orderId(5)], [trackingId("580000000000000002"), trackingId("580000000000000003")]));
  assert.equal(flow.current.key, "580000000000000002", "a skipped page is not asked again");
  flow.skipAll();
  assert.equal(flow.current, null);
  assert.equal(flow.latest.questions.tracking_ids.length, 2, "skips send nothing");
});
