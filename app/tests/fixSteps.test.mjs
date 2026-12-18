// A problem's Fix, step by step: the steps of each kind, an answer moves on and a step it put right
// too is never shown, Skip passes over one, the place reads "2 of 5" as the steps left change; and the
// words of the logo prompt.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";
const { FixSteps, stepsOf } = await import("../src/lib/fixSteps.ts");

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
  tracking_id: "JY0000001234",
});
const logo = (hash) => ({ hash, pages: 4, orders: 4, picture: null, page: null, tracking_id: null });
const read = ({ order_ids = [], tracking_ids = [], couriers = [], logos = [], shops = [], repeats = [] } = {}) => ({
  questions: { order_ids, tracking_ids, couriers },
  logos,
  shops: { accounts: [], shops },
  repeats,
});

test("each problem's steps: a step per logo, page run, courier group or order; shops and picks one each", () => {
  const all = read({
    order_ids: [orderId(2), orderId(5)],
    tracking_ids: [trackingId("580000000000000002")],
    couriers: [courier("|J&T Express,SiCepat")],
    logos: [logo("hash-1"), logo("hash-2")],
    shops: [{ name: "Toko Gamma", orders: 2 }, { name: "Toko Delta", orders: 1 }],
    repeats: [{ order_id: "580000000000000003", difference: "tracking_id", copies: [], kept: 0, picked: false, saved: null }],
  });
  const keys = (kind) => stepsOf(kind, all).map((step) => [step.kind, step.key]);
  assert.deepEqual(keys("unknown_logo"), [["logo", "hash-1"], ["logo", "hash-2"]]);
  assert.deepEqual(keys("no_order_id"), [["order_id", "0:2"], ["order_id", "0:5"]]);
  assert.deepEqual(keys("courier_unknown"), [["courier", "|J&T Express,SiCepat"]]);
  assert.deepEqual(keys("no_tracking_id"), [["tracking_id", "580000000000000002"]]);
  assert.deepEqual(keys("no_account"), [["shops", "shops"]]);
  assert.deepEqual(keys("differs"), [["picks", "picks"]]);
  assert.deepEqual(stepsOf("no_account", read()), [], "every shop has an account: nothing to fix");
});

test("an answer moves on, a page a new form put right is not asked, Skip passes over one", () => {
  const fix = new FixSteps("no_order_id", read({ order_ids: [orderId(2), orderId(5), orderId(9)] }));
  assert.equal(fix.current.key, "0:2");
  assert.deepEqual(fix.place, { at: 1, of: 3 });
  fix.answered(read({ order_ids: [orderId(9)] }));
  assert.equal(fix.current.key, "0:9", "the form fitted page 5 too");
  assert.deepEqual(fix.place, { at: 2, of: 2 }, "the count follows what is left");
  fix.skip();
  assert.equal(fix.current, null, "the last step ends the fix");
  assert.equal(fix.latest.questions.order_ids.length, 1, "a skip sends nothing");
});

test("a step still there after its answer is not shown again", () => {
  const fix = new FixSteps("no_tracking_id", read({ tracking_ids: [trackingId("580000000000000002"), trackingId("580000000000000003")] }));
  fix.answered(read({ tracking_ids: [trackingId("580000000000000002"), trackingId("580000000000000003")] }));
  assert.equal(fix.current.key, "580000000000000003");
  assert.deepEqual(fix.place, { at: 2, of: 2 });
});

test("a pick keeps the pick open: it is one step until Close", () => {
  const changed = { order_id: "580000000000000003", difference: "courier", copies: [], kept: 0, picked: false, saved: null };
  const fix = new FixSteps("differs", read({ repeats: [changed] }));
  fix.update(read({ repeats: [{ ...changed, picked: true }] }));
  assert.equal(fix.current.kind, "picks");
  assert.equal(fix.latest.repeats[0].picked, true);
});

test("the logo prompt's words, and its place among the logos", () => {
  assert.equal(texts.logo.title, "Which courier is this logo?");
  assert.equal(texts.logo.notCourier, "Not a courier");
  assert.equal(texts.logo.dontKnow, "I don't know");
  assert.equal(texts.logo.counts(1, 4), "1 page · 4 orders");
  assert.equal(texts.logo.counts(4, 1), "4 pages · 1 order");
  assert.equal(texts.findings.logoStep(1, 3), "Logo 1 of 3");
  assert.equal(texts.findings.step(2, 5), "2 of 5");
});
