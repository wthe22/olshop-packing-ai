// The marks on the New batch file list: a file that cannot be read, one listed twice by its bytes
// and one a saved batch read, each greying *Read labels*; the stop once files are taken off; each
// file's status after a read, and the list as shown then.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { blockedFiles, fileStatuses, marker, marksByFile, shownOrder, stillListed, unfiledLines } = await import(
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
  const marks = marksByFile(listed, null);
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
  const marks = marksByFile(listed, stop);
  assert.deepEqual(names(marks, "C:/labels/a.pdf"), ["Not a PDF"], "not marked twice");
  assert.deepEqual(names(marks, "C:/labels/b.pdf"), ["Damaged PDF"]);
  assert.deepEqual(names(marks, "C:/labels/c.pdf"), ["Same file as file 2"]);
  assert.deepEqual(unfiledLines(stop, listed), ["The batch could not be read."]);
  assert.equal(marker(marks.get("C:/labels/b.pdf")), "Damaged PDF");
  assert.equal(marker([...marks.get("C:/labels/a.pdf"), ...marks.get("C:/labels/b.pdf")]), "2 problems");
});

test("after a read: each file says OK, its problems (before its warnings) or its warnings", () => {
  const order = (pages, ...what) => ({ pages, order_id: "580000000000000001", what });
  const found = report([
    fileReport("a.pdf"),
    fileReport("b.pdf", {
      rows: [
        { pages: [1, 3], order_id: null, what: [{ kind: "not_read", reason: "no_order_id" }] },
        order([4, 4], { kind: "no_slip" }),
      ],
    }),
    fileReport("c.pdf", { same_orders_as: ["d.pdf"], rows: [order([1, 1], { kind: "no_slip" }, { kind: "split" })] }),
  ]);
  const statuses = fileStatuses(found, []);
  assert.deepEqual(statuses.get("C:/labels/a.pdf"), { kind: "ok" });
  assert.deepEqual(statuses.get("C:/labels/b.pdf"), { kind: "problems", n: 3 }, "three pages with no Order ID");
  assert.deepEqual(statuses.get("C:/labels/c.pdf"), { kind: "warnings", n: 2 }, "an order once, whatever it holds, and the same orders");
  assert.deepEqual(fileStatuses(found, ["C:/labels/b.pdf"]).get("C:/labels/b.pdf"), { kind: "reading" });
  assert.equal(fileStatuses(null, []).size, 0, "before a read: none");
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

test("after a read the files it found nothing in come first, those with problems last, keeping their numbers", () => {
  const listed = [file("a.pdf"), file("b.pdf"), file("c.pdf"), file("d.pdf")];
  const found = report([
    fileReport("a.pdf", { rows: [{ pages: [2, 2], order_id: null, what: [{ kind: "not_read", reason: "no_order_id" }] }] }),
    fileReport("b.pdf", { rows: [{ pages: [1, 1], order_id: "580000000000000001", what: [{ kind: "no_slip" }] }] }),
    fileReport("c.pdf"),
    fileReport("d.pdf"),
  ]);
  const statuses = fileStatuses(found, []);
  assert.deepEqual(
    shownOrder(listed, statuses, found).map((item) => [item.file.name, item.number]),
    [["c.pdf", 3], ["d.pdf", 4], ["b.pdf", 2], ["a.pdf", 1]],
  );
  assert.deepEqual(
    shownOrder(listed, fileStatuses(found, ["C:/labels/a.pdf"]), found).map((item) => item.number),
    [3, 4, 2, 1],
    "a file being read keeps its place",
  );
  assert.deepEqual(shownOrder(listed, new Map(), null).map((item) => item.number), [1, 2, 3, 4], "before a read");
});
