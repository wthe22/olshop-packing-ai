// The marks on the New batch file list: a file that cannot be read, one listed twice by its bytes
// and one a saved batch read, each greying *Read labels*; what a read found of a file; the stop
// once files are taken off; and the list as shown after a read that found something.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { blockedFiles, marker, marksByFile, shownOrder, stillListed, unfiledLines } = await import(
  "../src/lib/readProblems.ts"
);

const file = (name, extra = {}) => ({
  path: `C:/labels/${name}`,
  name,
  sha256: name,
  size: 1,
  time: "09:00",
  pages: 4,
  used_in_batch: null,
  problem: null,
  ...extra,
});

const names = (marks, path) => (marks.get(path) ?? []).map((mark) => mark.name);
const report = (files, summary = [{ kind: "no_slip", count: 1, batches: [] }]) => ({ summary, files });
const fileReport = (name, extra = {}) => ({
  path: `C:/labels/${name}`,
  name,
  same_orders_as: [],
  used_in: [],
  rows: [],
  ...extra,
});

test("before a read: a file that cannot be read, the same bytes listed again and a file a batch used", () => {
  const listed = [
    file("a.pdf"),
    file("b.pdf", { problem: "locked" }),
    file("a copy.pdf", { sha256: "a.pdf" }),
    file("c.pdf", { used_in_batch: 2 }),
  ];
  const marks = marksByFile(listed, null, null);
  assert.deepEqual(names(marks, "C:/labels/a.pdf"), [], "the first of two is not marked");
  assert.deepEqual(names(marks, "C:/labels/b.pdf"), ["Password protected"]);
  assert.deepEqual(names(marks, "C:/labels/a copy.pdf"), ["Same file as file 1"]);
  assert.deepEqual(names(marks, "C:/labels/c.pdf"), ["Used in batch 2"]);
  assert.equal(blockedFiles(marks), 3);
  assert.match(marks.get("C:/labels/b.pdf")[0].help, /without the password/);
});

test("a stopped read marks its files once, and what it says about no listed file stands under the list", () => {
  const listed = [file("a.pdf", { problem: "not_pdf" }), file("b.pdf"), file("c.pdf")];
  const stop = {
    problems: [
      { path: "C:/labels/a.pdf", kind: "not_pdf" },
      { path: "C:/labels/b.pdf", kind: "damaged" },
      { path: "C:/labels/c.pdf", kind: "same_file", other: "C:/labels/b.pdf" },
      { path: null, kind: "other", message: "The batch could not be read." },
    ],
    rules: null,
  };
  const marks = marksByFile(listed, stop, null);
  assert.deepEqual(names(marks, "C:/labels/a.pdf"), ["Not a PDF"], "not marked twice");
  assert.deepEqual(names(marks, "C:/labels/b.pdf"), ["Damaged PDF"]);
  assert.deepEqual(names(marks, "C:/labels/c.pdf"), ["Same file as file 2"]);
  assert.deepEqual(unfiledLines(stop, listed), ["The batch could not be read."]);
  assert.equal(marker(marks.get("C:/labels/b.pdf")), "Damaged PDF");
  assert.equal(marker([...marks.get("C:/labels/a.pdf"), ...marks.get("C:/labels/b.pdf")]), "2 problems");
});

test("after a read: files with the same orders name each other by number, and a file whose orders were saved", () => {
  const listed = [file("a.pdf"), file("b.pdf"), file("c.pdf")];
  const found = report([
    fileReport("a.pdf", { same_orders_as: ["c.pdf"] }),
    fileReport("b.pdf", { used_in: [1, 2] }),
    fileReport("c.pdf", { same_orders_as: ["a.pdf"] }),
  ]);
  const marks = marksByFile(listed, null, found);
  assert.deepEqual(names(marks, "C:/labels/a.pdf"), ["Same orders as file 3"]);
  assert.deepEqual(names(marks, "C:/labels/c.pdf"), ["Same orders as file 1"]);
  assert.deepEqual(names(marks, "C:/labels/b.pdf"), ["Used in batch 1 and 2"]);
  assert.equal(blockedFiles(marks), 0, "a read went through: nothing greys Read labels");
});

test("a file taken off takes its own problems, and a Same file goes with either file", () => {
  const stop = {
    problems: [
      { path: "C:/labels/a.pdf", kind: "locked" },
      { path: "C:/labels/c.pdf", kind: "same_file", other: "C:/labels/b.pdf" },
      { path: null, kind: "other", message: "The batch could not be read." },
    ],
    rules: null,
  };
  const all = [file("a.pdf"), file("b.pdf"), file("c.pdf")];
  assert.deepEqual(stillListed(stop, all).problems.map((problem) => problem.path), ["C:/labels/a.pdf", "C:/labels/c.pdf"]);
  assert.deepEqual(stillListed(stop, [file("a.pdf"), file("c.pdf")]).problems.length, 1, "b is gone");
  assert.equal(stillListed(stop, [file("b.pdf")]), null);
  assert.equal(stillListed(null, all), null);
  const rules = { file: "parser.toml", path: "D:/data/parser.toml", line: 3, text: "x =", reason: "expected a value" };
  assert.deepEqual(stillListed({ problems: [], rules }, all), { problems: [], rules }, "the rules file stays wrong");
});

test("after a read that found something, the files it found nothing in come first, keeping their numbers", () => {
  const listed = [file("a.pdf"), file("b.pdf"), file("c.pdf")];
  const found = report([fileReport("a.pdf", { rows: [{ pages: [2, 2], order_id: null, what: [] }] }), fileReport("b.pdf"), fileReport("c.pdf")]);
  const marks = marksByFile(listed, null, found);
  assert.deepEqual(
    shownOrder(listed, marks, found).map((item) => [item.file.name, item.number]),
    [["b.pdf", 2], ["c.pdf", 3], ["a.pdf", 1]],
  );
  const quiet = report([], []);
  assert.deepEqual(
    shownOrder(listed, marks, quiet).map((item) => item.number),
    [1, 2, 3],
    "nothing found: the reading order",
  );
  assert.deepEqual(shownOrder(listed, marks, null).map((item) => item.number), [1, 2, 3]);
});
