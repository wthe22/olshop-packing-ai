// A finding's Fix, step by step: the steps of each kind for the finding's own files and orders, an
// answer moves on and a step it put right too is never shown, Skip passes over one, the place reads
// "2 of 5" as the steps left change; and the words of the logo prompt.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";
const { FixSteps, picksIn, shopsIn, stepsOf } = await import("../src/lib/fixSteps.ts");

const at = (input, page) => ({ input, page });
const orderId = (page, input = 0) => ({ at: at(input, page), file: "a.pdf", last: page, guess: null });
const trackingId = (order, input = 0) => ({ order_id: order, at: at(input, 4), file: "a.pdf", courier: null, guess: null });
const courier = (key, input = 0) => ({
  key,
  logos: [],
  forms: ["J&T Express", "SiCepat"],
  order_ids: ["580000000000000001"],
  at: at(input, 6),
  file: "a.pdf",
  tracking_id: "JY0000001234",
});
const logo = (hash, files = [0]) => ({ hash, pages: 4, orders: 4, picture: null, page: null, tracking_id: null, files });
const read = ({ order_ids = [], tracking_ids = [], couriers = [], logos = [], shops = [], repeats = [] } = {}) => ({
  questions: { order_ids, tracking_ids, couriers },
  logos,
  shops: { accounts: [], shops },
  repeats,
});
// A finding's Fix: its kind, its files and its orders.
const scope = (kind, files = [0], orders = []) => ({ kind, files, orders });
const changed = { order_id: "580000000000000003", difference: "courier", copies: [], kept: 0, picked: false, saved: null };

test("each finding's steps: a step per logo, page run, courier group or order of its files; shops and picks one each", () => {
  const all = read({
    order_ids: [orderId(2), orderId(5), orderId(3, 1)],
    tracking_ids: [trackingId("580000000000000002"), trackingId("580000000000000004", 1)],
    couriers: [courier("0|J&T Express,SiCepat"), courier("1|J&T Express,SiCepat", 1)],
    logos: [logo("hash-1"), logo("hash-2", [0, 1]), logo("hash-3", [1])],
    shops: [{ name: "Toko Gamma", orders: 2, files: [0] }, { name: "Toko Delta", orders: 1, files: [1] }],
    repeats: [{ ...changed, difference: "tracking_id" }],
  });
  const keys = (kind, files) => stepsOf(scope(kind, files, ["580000000000000003"]), all).map((step) => [step.kind, step.key]);
  assert.deepEqual(keys("unknown_logo"), [["logo", "hash-1"], ["logo", "hash-2"]], "a logo on two files is asked from either");
  assert.deepEqual(keys("no_order_id"), [["order_id", "0:2"], ["order_id", "0:5"]]);
  assert.deepEqual(keys("no_order_id", [1]), [["order_id", "1:3"]], "only the finding's own file");
  assert.deepEqual(keys("courier_unknown"), [["courier", "0|J&T Express,SiCepat"]]);
  assert.deepEqual(keys("no_tracking_id"), [["tracking_id", "580000000000000002"]]);
  assert.deepEqual(keys("no_account"), [["shops", "shops"]]);
  assert.deepEqual(keys("differs", [0, 1]), [["picks", "picks"]]);
  assert.deepEqual(stepsOf(scope("no_account"), read()), [], "every shop has an account: nothing to fix");
  assert.deepEqual(shopsIn(scope("no_account", [1]), all).shops.map((shop) => shop.name), ["Toko Delta"]);
  assert.deepEqual(picksIn(scope("differs", [0, 1], ["580000000000000009"]), all), [], "another set's orders");
});

test("an answer moves on, a page a new form put right is not asked, Skip passes over one", () => {
  const fix = new FixSteps(scope("no_order_id"), read({ order_ids: [orderId(2), orderId(5), orderId(9)] }));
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
  const fix = new FixSteps(scope("no_tracking_id"), read({ tracking_ids: [trackingId("580000000000000002"), trackingId("580000000000000003")] }));
  fix.answered(read({ tracking_ids: [trackingId("580000000000000002"), trackingId("580000000000000003")] }));
  assert.equal(fix.current.key, "580000000000000003");
  assert.deepEqual(fix.place, { at: 2, of: 2 });
});

test("a pick keeps the pick open: it is one step until Close", () => {
  const fix = new FixSteps(scope("differs", [0], ["580000000000000003"]), read({ repeats: [changed] }));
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
