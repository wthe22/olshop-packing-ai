// What a read found: the problems apart from the warnings, a row per kind in words, the table each row
// opens, what a file holds counted as the cards count, what a fix has put right since the read, and
// the files a read again reads first.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { fileCounts, fileWarnings, findingRows, fixedCount, hasProblems, kindOf, problemFiles } = await import("../src/lib/findings.ts");
const { texts } = await import("../src/texts.ts");

const line = (kind, count, batches = []) => ({ kind, count, batches });
const order = (pages, id, ...what) => ({ pages, order_id: id, what });

// a.pdf: nothing; b.pdf: 3 pages with no Order ID and an order with no tracking ID typed by hand;
// c.pdf: an order whose courier the clues dispute, saved in batch 1, and the same orders as d.pdf;
// e.pdf: an order with no area read and no packing list, its two copies on two pages.
const report = {
  summary: [
    line("no_order_id", 3),
    line("courier_unknown", 1),
    line("no_tracking_id", 1),
    line("typed", 1),
    line("saved_earlier", 1, [1]),
    line("same_orders", 1),
  ],
  files: [
    { path: "C:/labels/a.pdf", name: "a.pdf", same_orders_as: [], used_in: [], rows: [] },
    {
      path: "C:/labels/b.pdf",
      name: "b.pdf",
      same_orders_as: [],
      used_in: [],
      rows: [
        order([1, 3], null, { kind: "not_read", reason: "no_order_id" }),
        order([4, 4], "580000000000000009", { kind: "no_tracking_id" }, { kind: "typed", field: "courier" }),
      ],
    },
    {
      path: "C:/labels/c.pdf",
      name: "c.pdf",
      same_orders_as: ["d.pdf"],
      used_in: [],
      rows: [
        order([2, 2], "580000000000000002", { kind: "courier_doubt", logos: ["J&T Express"], forms: ["SiCepat"] }),
        order([5, 5], "580000000000000001", { kind: "saved_in", batch: 1 }),
      ],
    },
    {
      path: "C:/labels/e.pdf",
      name: "e.pdf",
      same_orders_as: [],
      used_in: [],
      rows: [
        order([1, 1], "580000000000000005", { kind: "no_area" }, { kind: "no_slip" }),
        order([2, 2], "580000000000000005", { kind: "repeat" }),
      ],
    },
  ],
};

test("the problems stand apart from the warnings, each row its count and words", () => {
  const rows = findingRows(report);
  assert.deepEqual(
    rows.problems.map((row) => [row.count, row.words]),
    [
      [3, "pages with no Order ID"],
      [1, "order with an unknown courier"],
      [1, "order with no tracking ID"],
    ],
  );
  assert.deepEqual(
    rows.warnings.map((row) => [row.count, row.words]),
    [
      [1, "order with values given by hand"],
      [1, "order saved in batch 1, left out"],
      [1, "file holds the same orders"],
    ],
  );
  assert.equal(hasProblems(report), true);
  assert.equal(hasProblems({ summary: [line("no_slip", 2)], files: [] }), false, "warnings only: on to the Sort screen");
});

test("a row's table: its orders or pages, and what more is known under the kind's head", () => {
  const rows = findingRows(report);
  const row = (kind) => [...rows.problems, ...rows.warnings].find((found) => found.kind === kind).lines;
  assert.deepEqual(row("no_order_id"), [{ order: "", file: "b.pdf", pages: "p. 1–3", detail: null }]);
  assert.deepEqual(row("courier_unknown"), [
    { order: "580000000000000002", file: "c.pdf", pages: "p. 2", detail: "Logo J&T Express, tracking ID fits SiCepat" },
  ]);
  assert.deepEqual(row("typed"), [{ order: "580000000000000009", file: "b.pdf", pages: "p. 4", detail: "Courier" }]);
  assert.equal(row("saved_earlier")[0].detail, null, "one batch: the row says it");
  assert.deepEqual(row("same_orders"), [{ order: "", file: "c.pdf", pages: "", detail: "d.pdf" }]);
  assert.equal(kindOf({ kind: "not_read", reason: "packing_list" }), "packing_list");
  assert.equal(kindOf({ kind: "not_read", reason: "other_order" }), "not_read");
  assert.equal(kindOf({ kind: "repeat" }), "repeats");
});

test("a file counts each page or order once, and the files with problems are read first", () => {
  const counts = fileCounts(report);
  assert.deepEqual(counts.get("C:/labels/a.pdf"), { problems: 0, warnings: 0 });
  assert.deepEqual(counts.get("C:/labels/b.pdf"), { problems: 4, warnings: 0 }, "a problem's order is no warning too");
  assert.deepEqual(counts.get("C:/labels/e.pdf"), { problems: 0, warnings: 1 }, "an order once, whatever it holds");
  assert.deepEqual(counts.get("C:/labels/c.pdf"), { problems: 1, warnings: 2 });
  assert.deepEqual(problemFiles(report), ["C:/labels/b.pdf", "C:/labels/c.pdf"]);
});

test("a fix counts on its row until the labels are read again", () => {
  const latest = { summary: [line("no_order_id", 1), line("courier_unknown", 2)], files: [] };
  assert.equal(fixedCount("no_order_id", report, latest), 2);
  assert.equal(fixedCount("no_tracking_id", report, latest), 1, "none left");
  assert.equal(fixedCount("courier_unknown", report, latest), 0, "more than before is no fix");
});

test("an order with no clue to its courier says so", () => {
  const file = { path: "C:/labels/f.pdf", name: "f.pdf", same_orders_as: [], used_in: [] };
  const plain = {
    summary: [line("courier_unknown", 1)],
    files: [{ ...file, rows: [order([1, 1], "580000000000000007", { kind: "courier_unknown" })] }],
  };
  assert.equal(findingRows(plain).problems[0].lines[0].detail, "No logo, tracking ID fits none");
});

test("two logos that disagree are both named, so a logo answered wrongly shows", () => {
  const file = { path: "C:/labels/g.pdf", name: "g.pdf", same_orders_as: [], used_in: [] };
  const what = { kind: "courier_doubt", logos: ["Anteraja", "IDX"], forms: ["IDX"] };
  const disputed = {
    summary: [line("courier_unknown", 1)],
    files: [{ ...file, rows: [order([1, 1], "580000000000000008", what)] }],
  };
  assert.equal(findingRows(disputed).problems[0].lines[0].detail, "Logos Anteraja and IDX, tracking ID fits IDX");
  assert.equal(texts.questions.courier.clues(["Anteraja", "IDX"], ["IDX"]), "The logos say Anteraja and IDX, the tracking ID fits IDX.");
  assert.equal(texts.questions.courier.clues(["SPX"], []), "The logo says SPX, the tracking ID fits no courier.");
});

test("an order with no ship-by date, or kept with a page that is no label, is warned for", () => {
  const file = { path: "C:/labels/h.pdf", name: "h.pdf", same_orders_as: [], used_in: [] };
  const read = {
    summary: [line("unknown_page", 1), line("no_ship_by", 1)],
    files: [
      {
        ...file,
        rows: [
          order([1, 2], "580000000000000010", { kind: "unknown_page", page: 2 }),
          order([3, 3], "580000000000000011", { kind: "no_ship_by" }),
        ],
      },
    ],
  };
  const rows = findingRows(read);
  assert.deepEqual(
    rows.warnings.map((row) => [row.count, row.words]),
    [
      [1, "order with a page that is no label"],
      [1, "order with no ship-by date read"],
    ],
  );
  assert.equal(rows.problems.length, 0);
  assert.equal(rows.warnings[0].lines[0].detail, "p. 2");
  assert.equal(rows.warnings[1].lines[0].detail, null);
  assert.match(texts.findings.hint.unknown_page, /Parse rules, Packing list/);
  assert.match(texts.findings.hint.no_ship_by, /Parse rules, Ship by/);
});

test("each file's warnings: its own rows, counted as the batch's, and the same orders named by number", () => {
  const read = {
    summary: [
      { kind: "unknown_logo", count: 1, batches: [] },
      { kind: "not_read", count: 3, batches: [] },
      { kind: "no_slip", count: 2, batches: [] },
      { kind: "saved_earlier", count: 2, batches: [1, 2] },
      { kind: "same_orders", count: 2, batches: [] },
    ],
    files: [
      {
        path: "C:/labels/a.pdf",
        name: "a.pdf",
        same_orders_as: ["b.pdf"],
        used_in: [],
        rows: [
          { pages: [1, 2], order_id: null, what: [{ kind: "not_read", reason: "not_a_label" }] },
          { pages: [3, 3], order_id: "580000000000000001", what: [{ kind: "no_slip" }, { kind: "unknown_logo" }] },
          { pages: [4, 4], order_id: "580000000000000002", what: [{ kind: "saved_in", batch: 2 }] },
        ],
      },
      {
        path: "C:/labels/b.pdf",
        name: "b.pdf",
        same_orders_as: ["a.pdf"],
        used_in: [],
        rows: [{ pages: [5, 5], order_id: null, what: [{ kind: "not_read", reason: "not_a_label" }] }],
      },
      { path: "C:/labels/c.pdf", name: "c.pdf", same_orders_as: [], used_in: [], rows: [] },
    ],
  };
  const warnings = fileWarnings(read);
  const shown = (path) => warnings.get(path).map((row) => [row.kind, row.count, row.words]);
  assert.deepEqual(shown("C:/labels/a.pdf"), [
    ["not_read", 2, "pages left out"],
    ["no_slip", 1, "order with no packing list"],
    ["saved_earlier", 1, "order saved in batch 2, left out"],
    ["same_orders", 0, "Same orders as file 2"],
  ], "a problem is no row here; a run of pages by its pages; the file's own batch");
  assert.deepEqual(shown("C:/labels/b.pdf"), [
    ["not_read", 1, "page left out"],
    ["same_orders", 0, "Same orders as file 1"],
  ]);
  assert.equal(warnings.has("C:/labels/c.pdf"), false, "nothing found: no rows");
  assert.deepEqual(
    warnings.get("C:/labels/a.pdf")[2].lines.map((found) => [found.order, found.file, found.detail]),
    [["580000000000000002", "a.pdf", null]],
    "one batch: said on the row, not on its lines",
  );
});
