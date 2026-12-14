// A stopped read's problems on the file list: grouped under their files, a file that does not
// open marked before any read, the rest under the list, and the words of each.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { marker, pageList, problemLine, problemsByFile, stillListed } = await import("../src/lib/readProblems.ts");

const file = (name, pages = 4) => ({
  path: `C:/labels/${name}`,
  name,
  sha256: name,
  size: 1,
  time: "09:00",
  pages,
  used_in_batch: null,
});

test("pages are listed with a run of three or more as its ends", () => {
  assert.equal(pageList([1, 2, 3, 4, 7, 9, 10]), "1–4, 7, 9, 10");
  assert.equal(pageList([5]), "5");
  assert.equal(pageList([]), "");
});

test("each problem is worded short, with its pages and what to do", () => {
  assert.deepEqual(problemLine({ path: "C:/labels/a.pdf", pages: [1, 2, 3], kind: "no_slip" }, []), {
    name: "No packing slip",
    pages: "pages 1–3",
    help: "In the seller centre, download the labels again with Shipping label + Packing slip.",
  });
  const mixed = problemLine({
    path: "C:/labels/a.pdf",
    pages: [4],
    kind: "continues_another",
    order_id: "580000000000000002",
    copy_of: "580000000000000001",
  }, []);
  assert.equal(mixed.pages, "page 4");
  assert.match(mixed.help, /580000000000000002 follows the label of order 580000000000000001/);
  assert.deepEqual(problemLine({ path: null, pages: [], kind: "other", message: "All 3 orders were already saved today." }, []), {
    name: "All 3 orders were already saved today.",
    pages: "",
    help: "",
  });
});

test("problems stand under their files; a file without pages is marked before any read", () => {
  const listed = [file("a.pdf"), file("b.pdf", null), file("c.pdf")];
  const before = problemsByFile(listed, null);
  assert.deepEqual([...before.byFile.keys()], ["C:/labels/b.pdf"]);
  assert.equal(marker(before.byFile.get("C:/labels/b.pdf")), "Not a readable PDF");

  const stop = {
    problems: [
      { path: "C:/labels/b.pdf", pages: [], kind: "not_pdf" },
      { path: "C:/labels/c.pdf", pages: [1, 2], kind: "no_slip" },
      { path: "C:/labels/c.pdf", pages: [5], kind: "packing_list" },
      { path: null, pages: [], kind: "other", message: "The batch stopped." },
    ],
  };
  const after = problemsByFile(listed, stop);
  assert.equal(after.byFile.get("C:/labels/b.pdf").length, 1, "not marked twice");
  assert.equal(marker(after.byFile.get("C:/labels/c.pdf")), "2 problems");
  assert.deepEqual(after.unfiled.map((line) => line.name), ["The batch stopped."]);
  assert.equal(after.byFile.has("C:/labels/a.pdf"), false);
});

test("two files of one name keep their own problems", () => {
  const listed = [file("a.pdf"), { ...file("a.pdf"), path: "D:/other/a.pdf", sha256: "other" }];
  const stop = { problems: [{ path: "D:/other/a.pdf", pages: [2], kind: "no_slip" }] };
  const { byFile } = problemsByFile(listed, stop);
  assert.deepEqual([...byFile.keys()], ["D:/other/a.pdf"]);
  assert.equal(stillListed(stop, [listed[0]]), null, "the file taken off takes its problem along");
});

test("a file taken off takes only its own problems; one about the whole selection goes", () => {
  const stop = {
    problems: [
      { path: "C:/labels/a.pdf", pages: [1], kind: "no_slip" },
      { path: "C:/labels/b.pdf", pages: [2], kind: "packing_list" },
      { path: null, pages: [], kind: "other", message: "All 3 orders were already saved today." },
    ],
  };
  assert.deepEqual(
    stillListed(stop, [file("b.pdf")]).problems.map((problem) => problem.path),
    ["C:/labels/b.pdf"],
  );
  assert.deepEqual(stillListed(stop, [file("a.pdf"), file("b.pdf"), file("c.pdf")]).problems.length, 2, "a file added");
  assert.equal(stillListed(stop, []), null);
  assert.equal(stillListed({ problems: [stop.problems[0]] }, [file("b.pdf")]), null);
  assert.equal(stillListed(null, [file("b.pdf")]), null);
});

test("files with the same orders name each other while both are listed", () => {
  const same = (name, others, orders = 2) => ({
    path: `C:/labels/${name}`,
    pages: [],
    kind: "same_orders",
    orders,
    others: others.map((other) => `C:/labels/${other}`),
  });
  const stop = { problems: [same("b.pdf", ["d.pdf"]), same("d.pdf", ["b.pdf"])] };
  const listed = [file("a.pdf"), file("b.pdf"), file("c.pdf"), file("d.pdf")];
  assert.deepEqual(problemLine(stop.problems[0], listed), {
    name: "Same 2 orders as file 4",
    pages: "",
    help: "One of them may be a reprint. Take one off and read again.",
  });
  assert.equal(problemLine(same("a.pdf", ["b.pdf", "c.pdf"], 1), listed).name, "Same 1 order as files 2 and 3");
  assert.equal(
    stillListed(stop, [file("a.pdf"), file("b.pdf"), file("c.pdf")]),
    null,
    "with d taken off, b holds the same orders as no file listed",
  );
  const three = { problems: [same("a.pdf", ["b.pdf", "c.pdf"])] };
  assert.deepEqual(stillListed(three, [file("a.pdf"), file("c.pdf")]).problems[0].others, ["C:/labels/c.pdf"]);
});
