// A finding's Fix, step by step: the steps of each kind for the finding's own files and orders, an
// answer moves on and a step it put right too is never shown, Skip passes over one, the place reads
// "2 of 5" as the steps left change; and the words of the logo prompt.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";
import { askCourier, askOrderId, askTrackingId, at, copy, logo, readOf, repeated } from "./fixtures.ts";
const { FixSteps, picksIn, shopsIn, stepsOf } = await import("../src/lib/fixSteps.ts");

const orderId = (page, input = 0) => askOrderId(page, { at: at(input, page) });
const trackingId = (order, input = 0) => askTrackingId(order, { at: at(input, 4) });
const courier = (key, input = 0) => askCourier(key, { at: at(input, 6) });
const logoOf = (hash, files = [0]) => logo({ hash, files });
const read = ({ order_ids = [], tracking_ids = [], couriers = [], logos = [], shops = [], repeats = [] } = {}) =>
  readOf(["a.pdf", "b.pdf"], { questions: { order_ids, tracking_ids, couriers }, logos, shops: { accounts: [], shops }, repeats });
// A finding's Fix: its kind, its files and its orders.
const scope = (kind, files = [0], orders = []) => ({ kind, files, orders });
const changed = repeated("580000000000000003", [copy(1, 1), copy(2, 2)], { difference: "courier" });

test("each finding's steps: a step per logo, page run, courier group or order of its files; shops and picks one each", () => {
  const all = read({
    order_ids: [orderId(2), orderId(5), orderId(3, 1)],
    tracking_ids: [trackingId("580000000000000002"), trackingId("580000000000000004", 1)],
    couriers: [courier("0|J&T Express,SiCepat"), courier("1|J&T Express,SiCepat", 1)],
    logos: [logoOf("hash-1"), logoOf("hash-2", [0, 1]), logoOf("hash-3", [1])],
    shops: [{ name: "Toko Gamma", orders: 2, files: [0], at: at(0, 1) }, { name: "Toko Delta", orders: 1, files: [1], at: at(1, 1) }],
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
