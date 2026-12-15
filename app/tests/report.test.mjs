// A read's Warnings card in words: a line for each kind counted, and the Details rows of the files
// the read found something in.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { detailFiles, nothingToWarn, summaryText, whatText } = await import("../src/lib/report.ts");

test("each kind counted is one short line", () => {
  const line = (kind, count, batches = []) => summaryText({ kind, count, batches });
  assert.equal(line("not_read", 2), "Cannot read 2 pages");
  assert.equal(line("missing_info", 1), "Cannot read all info of 1 order");
  assert.equal(line("typed", 3), "3 orders with values given by hand");
  assert.equal(line("no_slip", 1), "1 order has no packing list");
  assert.equal(line("courier_doubt", 2), "2 orders with conflicting courier clues");
  assert.equal(line("repeats", 4), "4 repeated copies left out");
  assert.equal(line("saved_earlier", 3, [1, 2]), "3 orders already saved in batch 1 and 2, left out");
});

test("what is wrong with a page or an order, in a few words", () => {
  assert.equal(whatText({ kind: "not_read", reason: "no_order_id" }), "No Order ID, left out");
  assert.equal(
    whatText({ kind: "courier_doubt", logo: "J&T Express", forms: ["SiCepat"] }),
    "Courier unclear: the logo says J&T Express, the tracking ID fits SiCepat",
  );
  assert.equal(
    whatText({ kind: "courier_doubt", logo: null, forms: ["IDX", "J&T Express", "SiCepat"] }),
    "Courier unclear: the tracking ID fits IDX, J&T Express or SiCepat, no logo",
  );
  assert.equal(whatText({ kind: "typed", field: "tracking_id" }), "Tracking ID typed");
  assert.equal(whatText({ kind: "saved_in", batch: 2 }), "Already saved in batch 2, left out");
});

test("Details lists only the files with something found, each thing wrong a line of its row", () => {
  const found = {
    summary: [{ kind: "no_slip", count: 1, batches: [] }],
    files: [
      { path: "C:/labels/a.pdf", name: "a.pdf", same_orders_as: [], used_in: [], rows: [] },
      {
        path: "C:/labels/b.pdf",
        name: "b.pdf",
        same_orders_as: ["c.pdf"],
        used_in: [],
        rows: [
          { pages: [1, 1], order_id: null, what: [{ kind: "not_read", reason: "not_a_label" }] },
          { pages: [3, 4], order_id: "580000000000000001", what: [{ kind: "no_slip" }, { kind: "no_area" }] },
        ],
      },
    ],
  };
  assert.deepEqual(detailFiles(found), [
    {
      path: "C:/labels/b.pdf",
      name: "b.pdf",
      lines: ["Same orders as c.pdf"],
      rows: [
        { pages: "1", order: "", what: ["Not a label, left out"] },
        { pages: "3–4", order: "580000000000000001", what: ["No packing list", "No area read"] },
      ],
    },
  ]);
  assert.equal(nothingToWarn({ summary: [], files: [] }, []), true);
  assert.equal(nothingToWarn(found, []), false);
  assert.equal(nothingToWarn({ summary: [], files: [] }, [{}]), false, "a repeat to look at");
});
