// The Day screen's and Settings' lines: the counts read singular where they should.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";

test("the Day screen's counts read singular where they should", () => {
  assert.deepEqual(
    [1, 88].map((n) => [texts.day.orderWord(n), texts.day.contentWord(n)]),
    [
      ["order", "content"],
      ["orders", "contents"],
    ],
  );
  const words = texts.repeats;
  assert.equal(words.leftOut(14), "14 copies left out", "worded as on New batch and the Plan screen");
  assert.deepEqual(
    [words.pages(12, 13), words.keptBatch(1)],
    ["p. 12–13", "batch 1's copy"],
  );
  assert.deepEqual(
    ["packing_list", "not_a_label", "no_order_id", "other_order"].map((reason) => texts.day.pageReason(reason)),
    ["Packing list, not a label", "Not a label or part of one", "No Order ID read", "Names another order than its label"],
    "every reason pages are in no copy, said plainly",
  );
  assert.equal(texts.day.notInFolder("1-SN.pdf"), "1-SN.pdf is not in the folder: Open and Print make it again.");
  assert.equal(texts.day.saved(2, 1), "Batch 2 saved: 1 group PDF.");
  const stats = (...counts) => texts.day.stats(...counts).map(({ n, word }) => `${n} ${word}`);
  assert.deepEqual(
    [stats(1, 1, 1), stats(2, 729, 5)],
    [
      ["1 batch", "1 order", "1 group PDF"],
      ["2 batches", "729 orders", "5 group PDFs"],
    ],
  );
  assert.equal(texts.day.batchFacts("09:12", 1, 129), "saved 09:12 · 1 file · 129 orders");
  assert.equal(texts.plan.duplicate("A"), "Same name as group A");
});
