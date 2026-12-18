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
    [
      words.leftOutLine("580000000000000042", words.where("labels_3.pdf", 12, 13), words.where("labels_1.pdf", 4, 4)),
      words.leftOutKept("580000000000000057", words.where("labels_2.pdf", 7, 7), 1),
      texts.day.leftOutPages(words.where("labels_2.pdf", 1, 1), "not_a_label"),
    ],
    [
      "580000000000000042 · labels_3.pdf p. 12–13 · the copy in labels_1.pdf p. 4 stays",
      "580000000000000057 · labels_2.pdf p. 7 · batch 1's copy stays",
      "labels_2.pdf p. 1 · not a label",
    ],
  );
  assert.deepEqual(
    [
      texts.day.notInFolder("1-SN.pdf"),
      texts.day.reprints(1, 3),
      texts.day.reprints(2, 1),
    ],
    [
      "1-SN.pdf is not in the folder: Open and Print make it again.",
      "Reprints · 1 file · 3 orders",
      "Reprints · 2 files · 1 order",
    ],
  );
  assert.equal(texts.day.saved(2, 1), "Batch 2 saved: 1 group PDF.");
  const stats = (...counts) => texts.day.stats(...counts).map(({ n, word }) => `${n} ${word}`);
  assert.deepEqual(
    [stats(1, 2, 3, 0), stats(2, 729, 5, 1)],
    [
      ["1 batch", "2 orders", "3 group PDFs"],
      ["2 batches", "729 orders", "5 group PDFs", "1 reprint"],
    ],
  );
  assert.equal(texts.day.batchFacts("09:12", 1, 129), "saved 09:12 · 1 file · 129 orders");
  assert.equal(texts.plan.duplicate("A"), "Same name as group A");
});
