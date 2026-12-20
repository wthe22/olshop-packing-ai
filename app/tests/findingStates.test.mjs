// What becomes of a read's findings while it stands: after × each line says what is left of it in the
// batch as it now is, matched by what it is about (the rows of a kind about one file in its files still
// listed; repeated orders and orders whose copies differ by their Order IDs, the copy kept as the batch
// now keeps it); nothing left is solved; a Fix keeps the count and says how much it put right. Also
// the numbers kept after ×, an added file the next one, and what the list says beside each file.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { fileFound, fileNumbers, findingStates, numberAdded } = await import("../src/lib/findingStates.ts");
const { findingsOf } = await import("../src/lib/findings.ts");
const { texts } = await import("../src/texts.ts");

const id = (n) => `58000000000000000${n}`;
const pathOf = (name) => `C:/labels/${name}.pdf`;

// A read of files, each `[name, its Order IDs in page order, its rows]`, the batch as the back end
// works it out: an order in several files is repeated, its first copy kept; its copies differ when
// `tracking` gives one file's copy another tracking ID; `picked`: the orders whose copy was picked.
function readOf(files, { tracking = {}, picked = [] } = {}) {
  const copies = new Map();
  let n = 0;
  files.forEach(([name, orders], at) =>
    orders.forEach((order, page) => {
      const copy = { copy: n++, file: at + 1, page_start: page + 1, page_end: page + 1, courier: "J&T Express" };
      copies.set(order, [...(copies.get(order) ?? []), { ...copy, tracking_id: tracking[order]?.[name] ?? "JY0000001234" }]);
    }),
  );
  const repeats = [...copies]
    .filter(([, list]) => list.length > 1)
    .map(([order_id, list]) => ({
      order_id,
      difference: new Set(list.map((copy) => copy.tracking_id)).size > 1 ? "tracking_id" : null,
      copies: list,
      kept: list[0].copy,
      picked: picked.includes(order_id),
      saved: null,
    }));
  return {
    inputs: files.map(([name, orders]) => ({ path: pathOf(name), name: `${name}.pdf`, orders: orders.length })),
    repeats,
    report: {
      summary: [],
      files: files.map(([name, , rows = []]) => ({ path: pathOf(name), name: `${name}.pdf`, used_in: [], rows })),
    },
  };
}

// The read's files but those named, listed, and the batch the back end makes of them.
const without = (files, off, options) => {
  const rest = files.filter(([name]) => !off.includes(name));
  return { listed: rest.map(([name]) => pathOf(name)), latest: readOf(rest, options) };
};

// Each line as it stands: its mark, its words, and how it is solved, or its files taken off.
function lines(files, off = [], options = {}) {
  const read = readOf(files, options.read);
  const findings = findingsOf(read);
  const now = off.length === 0 && !options.latest ? { listed: files.map(([name]) => pathOf(name)), latest: null } : without(files, off, options.latest);
  const states = findingStates(findings, read, now.listed, now.latest);
  return findings.map((finding) => {
    const state = states.get(finding.mark);
    const said = texts.findings.finding({ ...state, kind: finding.kind, left: state.left.map((input) => input + 1) });
    const fixed = state.fixed > 0 ? ` · ${texts.findings.fixed(state.fixed)}` : "";
    const how = state.solved ?? (state.gone.length > 0 ? `files ${state.gone.map((input) => input + 1)} struck` : "");
    return `${finding.mark} ${said}${fixed}${how ? ` (${how})` : ""}`;
  });
}

const page = (order, at, kind) => ({ pages: [at, at], order_id: order, what: [kind] });
const noOrderId = (at) => ({ pages: [at, at], order_id: null, what: [{ kind: "not_read", reason: "no_order_id" }] });

test("a warning in several files says what is left in those still listed; a problem about one file goes with it", () => {
  const files = [
    ["a", [id(1)], [noOrderId(2), page(id(1), 1, { kind: "no_slip" })]],
    ["b", [id(2), id(3)], [page(id(2), 1, { kind: "no_slip" }), page(id(3), 2, { kind: "no_slip" })]],
    ["c", [id(4)], [page(id(4), 1, { kind: "unknown_logo" })]],
  ];
  assert.deepEqual(lines(files), [
    "P1 1 page with no Order ID",
    "P2 1 order with an unknown logo",
    "W1 3 orders with no packing list",
  ]);
  assert.deepEqual(lines(files, ["b"]), [
    "P1 1 page with no Order ID",
    "P2 1 order with an unknown logo",
    "W1 1 order with no packing list (files 2 struck)",
  ]);
  assert.deepEqual(lines(files, ["a"]), [
    "P1 1 page with no Order ID (taken_off)",
    "P2 1 order with an unknown logo",
    "W1 2 orders with no packing list (files 1 struck)",
  ]);
  assert.deepEqual(lines(files, ["a", "b"]).slice(2), ["W1 3 orders with no packing list (taken_off)"], "as read once none is left");
});

test("a Fix keeps the line's count and says how much it put right; all of it solves the line", () => {
  const files = [["b", [id(1)], [noOrderId(2), noOrderId(5)]]];
  const read = readOf(files);
  const findings = findingsOf(read);
  const one = readOf([["b", [id(1)], [noOrderId(5)]]]);
  const state = (latest) => findingStates(findings, read, [pathOf("b")], latest).get("P1");
  assert.deepEqual([state(one).count, state(one).fixed, state(one).solved], [2, 1, null]);
  assert.deepEqual([state(readOf([["b", [id(1)]]])).fixed, state(readOf([["b", [id(1)]]])).solved], [2, "fixed"]);
  const more = readOf([["b", [id(1)], [noOrderId(2), noOrderId(5), noOrderId(6)]]]);
  assert.equal(state(more).fixed, 0, "more than before is no fix");
});

// The order in three files: file 1 holds a, b, c; file 2 the same; file 3 c and d.
const inThreeFiles = [
  ["one", [id(1), id(2), id(3)]],
  ["two", [id(1), id(2), id(3)]],
  ["three", [id(3), id(4)]],
];

test("in three files: × on each file in turn, each line as the batch now keeps the copies", () => {
  assert.deepEqual(lines(inThreeFiles), [
    "W1 1 order repeated: the copies in files 2 and 3 left out",
    "W2 All 3 orders repeated: the copies in file 2 left out",
  ]);
  assert.deepEqual(lines(inThreeFiles, ["one"]), [
    "W1 1 order repeated: the copy in file 3 left out (files 1 struck)",
    "W2 All 3 orders repeated: the copies in file 2 left out (taken_off)",
  ]);
  assert.deepEqual(lines(inThreeFiles, ["two"]), [
    "W1 1 order repeated: the copy in file 3 left out (files 2 struck)",
    "W2 All 3 orders repeated: the copies in file 2 left out (taken_off)",
  ]);
  assert.deepEqual(lines(inThreeFiles, ["three"]), [
    "W1 1 order repeated: the copy in file 2 left out (files 3 struck)",
    "W2 All 3 orders repeated: the copies in file 2 left out",
  ]);
});

test("in three files, × on file 1: the copy kept moves to file 2 in the line's table", () => {
  const read = readOf(inThreeFiles);
  const findings = findingsOf(read);
  const { listed, latest } = without(inThreeFiles, ["one"]);
  const w1 = findingStates(findings, read, listed, latest).get("W1");
  const kept = w1.copies[0].copies.find((copy) => copy.copy === w1.copies[0].kept);
  assert.equal(kept.file, 2, "file 2's copy, by its place in the read");
});

// Three files each sharing orders with the others: A 1, 2, 3, 5; B 2, 3, 4, 6; C 1, 4, 7.
const threeWay = [
  ["A", [id(1), id(2), id(3), id(5)]],
  ["B", [id(2), id(3), id(4), id(6)]],
  ["C", [id(1), id(4), id(7)]],
];

test("three ways: each file's marks, and × on each file solves the two lines it shares", () => {
  assert.deepEqual(lines(threeWay), [
    "W1 2 orders repeated: the copies in file 2 left out",
    "W2 1 order repeated: the copy in file 3 left out",
    "W3 1 order repeated: the copy in file 3 left out",
  ]);
  const read = readOf(threeWay);
  const findings = findingsOf(read);
  const states = findingStates(findings, read, threeWay.map(([name]) => pathOf(name)), null);
  const marks = (input) => fileFound(input, findings, states).marks.map((mark) => mark.mark);
  assert.deepEqual([marks(0), marks(1), marks(2)], [["W1", "W2"], ["W1", "W3"], ["W2", "W3"]]);
  const solved = (off) => lines(threeWay, [off]).filter((line) => line.endsWith("(taken_off)")).map((line) => line.slice(0, 2));
  assert.deepEqual([solved("A"), solved("B"), solved("C")], [["W1", "W2"], ["W1", "W3"], ["W2", "W3"]]);
  assert.equal(lines(threeWay, ["A"])[2], "W3 1 order repeated: the copy in file 3 left out", "as is");
});

test("orders whose copies differ: only those that still differ count; a file of another line changes nothing", () => {
  // Orders 1 and 2 in files a, b and c; c's copy of order 2 has another tracking ID, and so do b's and
  // c's of order 1.
  const files = [
    ["a", [id(1), id(2)]],
    ["b", [id(1), id(2)]],
    ["c", [id(1), id(2)]],
    ["d", [id(3)], [page(id(3), 1, { kind: "no_slip" })]],
  ];
  const tracking = { [id(1)]: { b: "JY0000009999", c: "JY0000009999" }, [id(2)]: { c: "JY0000009999" } };
  assert.deepEqual(lines(files, [], { read: { tracking } })[0], "P1 2 orders whose copies differ");
  assert.deepEqual(lines(files, ["c"], { read: { tracking }, latest: { tracking } })[0], "P1 1 order whose copies differ (files 3 struck)");
  assert.deepEqual(lines(files, ["d"], { read: { tracking }, latest: { tracking } })[0], "P1 2 orders whose copies differ");
  const picked = { read: { tracking }, latest: { tracking, picked: [id(1)] } };
  assert.deepEqual(lines(files, ["c"], picked)[0], "P1 1 order whose copies differ · 1 fixed: read again (fixed)");
  assert.deepEqual(lines(files, ["b", "c"], { read: { tracking }, latest: { tracking } })[0], "P1 2 orders whose copies differ (taken_off)");
});

test("numbers: kept when a file is taken off; an added file gets the next one, also after another is taken off", () => {
  const read = ["C:/a.pdf", "C:/b.pdf", "C:/c.pdf"];
  assert.deepEqual([...fileNumbers(null, read, new Map()).values()], [1, 2, 3], "before a read: the list's places");
  assert.deepEqual([...fileNumbers(read, ["C:/a.pdf", "C:/c.pdf"], new Map()).values()], [1, 3], "a gap is fine");
  let added = numberAdded(3, new Map(), ["C:/d.pdf"]);
  added = numberAdded(3, added, ["C:/e.pdf"]);
  assert.deepEqual([...added.entries()], [["C:/d.pdf", 4], ["C:/e.pdf", 5]]);
  const listed = ["C:/a.pdf", "C:/c.pdf", "C:/e.pdf"];
  assert.deepEqual([...fileNumbers(read, listed, added).values()], [1, 3, 5], "d taken off: e keeps 5");
  assert.deepEqual([...fileNumbers(read, ["C:/a.pdf", "C:/f.pdf"], added).values()], [1, 6], "a file with no number yet");
});

test("beside a file: OK, the marks of its findings with the solved ones struck, or Not read", () => {
  const read = readOf(inThreeFiles);
  const findings = findingsOf(read);
  const { listed, latest } = without(inThreeFiles, ["three"]);
  const states = findingStates(findings, read, listed, latest);
  assert.deepEqual(fileFound(0, findings, states), {
    kind: "marks",
    marks: [
      { mark: "W1", problem: false, solved: null },
      { mark: "W2", problem: false, solved: null },
    ],
  });
  const other = readOf([...inThreeFiles, ["four", [id(5)]]]);
  assert.deepEqual(fileFound(3, findingsOf(other), findingStates(findingsOf(other), other, [], null)), { kind: "ok" });
  assert.deepEqual(fileFound(null, findings, states), { kind: "not_read" });
  const gone = findingStates(findings, read, without(inThreeFiles, ["one"]).listed, without(inThreeFiles, ["one"]).latest);
  assert.deepEqual(fileFound(1, findings, gone).marks.map((mark) => mark.solved), [null, "taken_off"]);
});
