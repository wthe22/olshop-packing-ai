// What becomes of a read's findings while it stands: solved when its file is taken off (repeated
// orders: fewer than two of its files listed) or when a Fix put all of it right; a file taken off
// crossed out in a finding that still holds; the numbers kept after ×, an added file the next one; and
// what the list says beside each file.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { fileFound, fileNumbers, findingStates, numberAdded } = await import("../src/lib/findingStates.ts");

const finding = (mark, kind, files, count = 1) => ({
  mark,
  problem: mark.startsWith("P"),
  kind,
  files,
  left: kind === "repeats" ? files.slice(1) : [],
  count,
  batches: [],
  orders: [],
  lines: [],
  copies: [],
});

const p1 = finding("P1", "unknown_logo", [2], 3);
const p2 = finding("P2", "no_order_id", [3], 2);
const w1 = finding("W1", "repeats", [0, 1]);
const w2 = finding("W2", "repeats", [0, 1, 4]);
const w3 = finding("W3", "saved_earlier", [0], 11);
const findings = [p1, p2, w1, w2, w3];
const listedBut = (...off) => (input) => !off.includes(input);

test("as read, nothing is solved", () => {
  const states = findingStates(findings, listedBut(), null);
  assert.deepEqual([...states.values()].map((state) => state.solved), [false, false, false, false, false]);
});

test("× on a file: its own findings solved; repeated orders while two files are left still hold, the file crossed out", () => {
  const states = findingStates(findings, listedBut(1), null);
  assert.deepEqual(states.get("W1"), { solved: true, fixed: 0, gone: [1] }, "one file of two left");
  assert.deepEqual(states.get("W2"), { solved: false, fixed: 0, gone: [1] }, "files 1 and 5 still hold the order");
  assert.equal(states.get("W3").solved, false, "file 1 is still listed");
  assert.equal(findingStates(findings, listedBut(2), null).get("P1").solved, true);
});

test("Fix: a finding all put right is solved; part of it counts on its line and stays", () => {
  const latest = [{ ...p2, count: 1 }, w1, w2, w3];
  const states = findingStates(findings, listedBut(), latest);
  assert.deepEqual(states.get("P1"), { solved: true, fixed: 3, gone: [] }, "none left now");
  assert.deepEqual(states.get("P2"), { solved: false, fixed: 1, gone: [] }, "one of two pages");
  assert.equal(states.get("W1").fixed, 0, "a warning has no Fix");
  const more = findingStates(findings, listedBut(), [{ ...p1, count: 4 }, p2]);
  assert.equal(more.get("P1").fixed, 0, "more than before is no fix");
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
  const states = findingStates(findings, listedBut(1), null);
  assert.deepEqual(fileFound(0, findings, states), {
    kind: "marks",
    marks: [
      { mark: "W1", problem: false, solved: "taken_off" },
      { mark: "W2", problem: false, solved: null },
      { mark: "W3", problem: false, solved: null },
    ],
  });
  assert.deepEqual(fileFound(5, findings, states), { kind: "ok" });
  assert.deepEqual(fileFound(null, findings, states), { kind: "not_read" });
  const fixed = findingStates(findings, listedBut(), [p2, w1, w2, w3]);
  assert.deepEqual(fileFound(2, findings, fixed), { kind: "marks", marks: [{ mark: "P1", problem: true, solved: "fixed" }] });
});
