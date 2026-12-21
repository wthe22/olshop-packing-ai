// What a read found, one finding a kind for one set of files: a problem about one file a finding per
// file, a warning about one file one finding per kind naming every file that has it, repeated orders
// one per set of files (three files sharing an order its own beside the two-file ones, files holding
// the same orders "All n orders"), the problems P1 … and warnings W1 … numbered by the first file they
// name; each finding's words and table; and the files a read again reads first.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { findingKey, findingsOf, hasProblems, kindOf, problemInputs } = await import("../src/lib/findings.ts");
const { texts } = await import("../src/texts.ts");

const line = (kind, count, batches = []) => ({ kind, count, batches });
const order = (pages, id, ...what) => ({ pages, order_id: id, what });
const file = (name, rows = []) => ({ path: `C:/labels/${name}`, name, used_in: [], rows });
const input = (name, orders) => ({ path: `C:/labels/${name}`, name, pages: 4, orders, shops: [] });
const copy = (n, number) => ({ copy: n, file: number, page_start: n, page_end: n, courier: null, tracking_id: null });
const repeated = (id, copies, extra = {}) => ({
  order_id: id,
  difference: null,
  copies,
  kept: copies[0].copy,
  picked: false,
  saved: null,
  ...extra,
});
const words = (finding) => texts.findings.finding({ ...finding, left: finding.left.map((at) => at + 1) });
const shown = (findings) => findings.map((finding) => [finding.mark, words(finding), finding.files.map((at) => at + 1)]);

// a.pdf: nothing; b.pdf: 3 pages with no Order ID and an order with no tracking ID typed by hand;
// c.pdf: an order whose courier the clues dispute, and one saved in batch 1; d.pdf: an order with no
// area read and no packing list.
const read = {
  report: {
    summary: [line("no_order_id", 3), line("courier_unknown", 1), line("no_tracking_id", 1), line("typed", 1)],
    files: [
      file("a.pdf"),
      file("b.pdf", [
        order([1, 3], null, { kind: "not_read", reason: "no_order_id" }),
        order([4, 4], "580000000000000009", { kind: "no_tracking_id" }, { kind: "typed", field: "courier" }),
      ]),
      file("c.pdf", [
        order([2, 2], "580000000000000002", { kind: "courier_doubt", logos: ["J&T Express"], forms: ["SiCepat"] }),
        order([5, 5], "580000000000000001", { kind: "saved_in", batch: 1 }),
      ]),
      file("d.pdf", [order([1, 1], "580000000000000005", { kind: "no_area" }, { kind: "no_slip" })]),
    ],
  },
  repeats: [],
  inputs: [input("a.pdf", 0), input("b.pdf", 1), input("c.pdf", 2), input("d.pdf", 1)],
};

test("a kind about one file is a finding per file; problems and warnings are numbered by their first file", () => {
  const findings = findingsOf(read);
  assert.deepEqual(shown(findings), [
    ["P1", "3 pages with no Order ID", [2]],
    ["P2", "1 order with no tracking ID", [2]],
    ["P3", "1 order with an unknown courier", [3]],
    ["W1", "1 order with values given by hand", [2]],
    ["W2", "1 order saved in batch 1, left out", [3]],
    ["W3", "1 order with no area read", [4]],
    ["W4", "1 order with no packing list", [4]],
  ]);
  assert.deepEqual(findings.map((finding) => finding.problem), [true, true, true, false, false, false, false]);
  assert.equal(hasProblems(read.report), true);
  assert.equal(hasProblems({ summary: [line("no_slip", 2)], files: [] }), false, "warnings only: on to the Sort screen");
  assert.deepEqual(problemInputs(findings), [1, 2], "a read again reads b and c first");
});

test("a warning kind in several files is one finding naming them all; a problem stays one per file", () => {
  // a.pdf: an order with no ship-by date and no packing list; b.pdf: 2 pages with no Order ID and an
  // order with no packing list saved in batch 1; c.pdf: a page with no Order ID, an order with no
  // ship-by date and no packing list, and one with no packing list saved in batch 2.
  const many = {
    report: {
      summary: [],
      files: [
        file("a.pdf", [order([1, 1], "580000000000000003", { kind: "no_ship_by" }, { kind: "no_slip" })]),
        file("b.pdf", [
          order([1, 2], null, { kind: "not_read", reason: "no_order_id" }),
          order([3, 3], "580000000000000001", { kind: "no_slip" }, { kind: "saved_in", batch: 1 }),
        ]),
        file("c.pdf", [
          order([1, 1], null, { kind: "not_read", reason: "no_order_id" }),
          order([2, 2], "580000000000000002", { kind: "no_ship_by" }, { kind: "no_slip" }),
          order([3, 3], "580000000000000004", { kind: "no_slip" }, { kind: "saved_in", batch: 2 }),
        ]),
      ],
    },
    repeats: [],
    inputs: [],
  };
  const findings = findingsOf(many);
  assert.deepEqual(shown(findings), [
    ["P1", "2 pages with no Order ID", [2]],
    ["P2", "1 page with no Order ID", [3]],
    ["W1", "2 orders with no ship-by date read", [1, 3]],
    ["W2", "4 orders with no packing list", [1, 2, 3]],
    ["W3", "2 orders saved in batch 1 and 2, left out", [2, 3]],
  ]);
  const table = (mark) => findings.find((finding) => finding.mark === mark).lines.map((line) => [line.order, line.file, line.detail]);
  assert.deepEqual(table("W2"), [
    ["580000000000000003", "a.pdf", null],
    ["580000000000000001", "b.pdf", null],
    ["580000000000000002", "c.pdf", null],
    ["580000000000000004", "c.pdf", null],
  ], "file by file, as the tags, then by Order ID");
  assert.deepEqual(table("W3"), [
    ["580000000000000001", "b.pdf", "batch 1"],
    ["580000000000000004", "c.pdf", "batch 2"],
  ], "two batches: each line says its own");
  assert.equal(findings.find((finding) => finding.mark === "W2").orders.length, 4, "every file's Order IDs");
});

test("a finding's table: its orders or pages, and what more is known under the kind's head", () => {
  const findings = findingsOf(read);
  const lines = (kind) => findings.find((finding) => finding.kind === kind).lines;
  assert.deepEqual(lines("no_order_id"), [{ order: "", input: 1, file: "b.pdf", pages: "p. 1–3", firstPage: 1, detail: null }]);
  assert.deepEqual(lines("courier_unknown"), [
    { order: "580000000000000002", input: 2, file: "c.pdf", pages: "p. 2", firstPage: 2, detail: "Logo J&T Express, tracking ID fits SiCepat" },
  ]);
  assert.equal(lines("typed")[0].detail, "Courier");
  assert.equal(lines("saved_earlier")[0].detail, null, "one batch: the words say it");
  assert.deepEqual(findings.find((finding) => finding.kind === "no_tracking_id").orders, ["580000000000000009"]);
  assert.equal(kindOf({ kind: "not_read", reason: "packing_list" }), "packing_list");
  assert.equal(kindOf({ kind: "not_read", reason: "other_order" }), "not_read");
  assert.equal(kindOf({ kind: "repeat" }), "repeats");
});

test("repeated orders: one finding per set of files, three files sharing an order its own", () => {
  // Order 1 in files 1 and 2; orders 2 and 3 in files 2 and 3; order 4 in files 1, 2 and 3; order 5
  // twice in file 4.
  const repeats = {
    report: { summary: [line("repeats", 7)], files: [file("a.pdf"), file("b.pdf"), file("c.pdf"), file("d.pdf")] },
    inputs: [input("a.pdf", 2), input("b.pdf", 4), input("c.pdf", 3), input("d.pdf", 1)],
    repeats: [
      repeated("580000000000000001", [copy(1, 1), copy(2, 2)]),
      repeated("580000000000000002", [copy(3, 2), copy(4, 3)]),
      repeated("580000000000000003", [copy(5, 2), copy(6, 3)]),
      repeated("580000000000000004", [copy(7, 1), copy(8, 2), copy(9, 3)]),
      repeated("580000000000000005", [copy(10, 4), copy(11, 4)]),
    ],
  };
  assert.deepEqual(shown(findingsOf(repeats)), [
    ["W1", "1 order repeated: the copy in file 2 left out", [1, 2]],
    ["W2", "1 order repeated: the copies in files 2 and 3 left out", [1, 2, 3]],
    ["W3", "2 orders repeated: the copies in file 3 left out", [2, 3]],
    ["W4", "1 order repeated: the copy in file 4 left out", [4]],
  ]);
  assert.deepEqual(findingsOf(repeats)[2].orders, ["580000000000000002", "580000000000000003"]);
});

test("files holding the same orders: all of them repeated; copies that differ are a problem of their files", () => {
  const reprint = {
    report: { summary: [line("repeats", 2), line("differs", 1)], files: [file("a.pdf"), file("b.pdf"), file("c.pdf")] },
    inputs: [input("a.pdf", 1), input("b.pdf", 3), input("c.pdf", 2)],
    repeats: [
      repeated("580000000000000001", [copy(1, 1), copy(2, 2)], { difference: "tracking_id" }),
      repeated("580000000000000002", [copy(3, 2), copy(4, 3)]),
      repeated("580000000000000003", [copy(5, 2), copy(6, 3)]),
    ],
  };
  // b holds orders 1, 2 and 3 but c only 2 and 3: c is not b printed again.
  assert.deepEqual(shown(findingsOf(reprint)), [
    ["P1", "1 order whose copies differ", [1, 2]],
    ["W1", "2 orders repeated: the copies in file 3 left out", [2, 3]],
  ]);
  const same = { ...reprint, inputs: [input("a.pdf", 1), input("b.pdf", 2), input("c.pdf", 2)], repeats: reprint.repeats.slice(1) };
  assert.deepEqual(shown(findingsOf(same)), [["W1", "All 2 orders repeated: the copies in file 3 left out", [2, 3]]]);
  const picked = { ...reprint, repeats: [repeated("580000000000000001", [copy(1, 1), copy(2, 2)], { difference: "courier", picked: true, kept: 2 })] };
  assert.deepEqual(shown(findingsOf(picked)), [["W1", "1 order repeated: the copy in file 1 left out", [1, 2]]], "picked: the copy not picked");
  const keptSaved = { ...reprint, repeats: [repeated("580000000000000001", [copy(1, 1)], { kept: null, saved: { batch: 1 } })] };
  assert.deepEqual(findingsOf(keptSaved), [], "batch 1's copy kept: the order is its file's saved-earlier finding");
});

test("a finding is the same in two reads by its kind and its files' paths, of those kept", () => {
  const [p1] = findingsOf(read);
  const paths = ["C:/a.pdf", "C:/b.pdf"];
  assert.equal(findingKey(p1, paths), "no_order_id|C:/b.pdf|");
  assert.equal(findingKey(p1, paths, (input) => input !== 1), "no_order_id||", "its file not kept");
});

test("the clues of an unknown courier, a page that is no label and no ship-by date are said in the table", () => {
  const clues = (what) => {
    const one = { report: { summary: [], files: [file("f.pdf", [order([1, 1], "580000000000000007", what)])] }, repeats: [], inputs: [] };
    return findingsOf(one)[0].lines[0].detail;
  };
  assert.equal(clues({ kind: "courier_unknown" }), "No logo, tracking ID fits none");
  assert.equal(clues({ kind: "courier_doubt", logos: ["Anteraja", "IDX"], forms: ["IDX"] }), "Logos Anteraja and IDX, tracking ID fits IDX");
  assert.equal(clues({ kind: "unknown_page", page: 2 }), "p. 2");
  assert.equal(clues({ kind: "no_ship_by" }), null);
  assert.equal(texts.questions.courier.clues(["Anteraja", "IDX"], ["IDX"]), "The logos say Anteraja and IDX, the tracking ID fits IDX.");
  assert.match(texts.findings.hint.unknown_page, /Parse rules, Packing list/);
  assert.match(texts.findings.hint.no_ship_by, /Parse rules, Ship by/);
});
