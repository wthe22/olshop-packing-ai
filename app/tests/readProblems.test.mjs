// A stopped read's problems on the file list: grouped under their files, a file that does not
// open marked before any read, the rest under the list, and the words of each.
//
// Run in `app/`: `npm test`.

import { test } from "node:test";
import assert from "node:assert/strict";

import "./tsModule.mjs";
const { marker, pageList, problemLine, problemsByFile } = await import("../src/lib/readProblems.ts");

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
  assert.deepEqual(problemLine({ file: "a.pdf", pages: [1, 2, 3], kind: "no_slip" }), {
    name: "No packing slip",
    pages: "pages 1–3",
    help: "In the seller centre, download the labels again with Shipping label + Packing slip.",
  });
  const mixed = problemLine({
    file: "a.pdf",
    pages: [4],
    kind: "continues_another",
    order_id: "580000000000000002",
    copy_of: "580000000000000001",
  });
  assert.equal(mixed.pages, "page 4");
  assert.match(mixed.help, /580000000000000002 follows the label of order 580000000000000001/);
  assert.deepEqual(problemLine({ file: null, pages: [], kind: "other", message: "All 3 orders were already saved today." }), {
    name: "All 3 orders were already saved today.",
    pages: "",
    help: "",
  });
});

test("problems stand under their files; a file without pages is marked before any read", () => {
  const listed = [file("a.pdf"), file("b.pdf", null), file("c.pdf")];
  const before = problemsByFile(listed, null);
  assert.deepEqual([...before.byFile.keys()], ["b.pdf"]);
  assert.equal(marker(before.byFile.get("b.pdf")), "Not a readable PDF");

  const stop = {
    problems: [
      { file: "b.pdf", pages: [], kind: "not_pdf" },
      { file: "c.pdf", pages: [1, 2], kind: "no_slip" },
      { file: "c.pdf", pages: [5], kind: "packing_list" },
      { file: null, pages: [], kind: "other", message: "The batch stopped." },
    ],
  };
  const after = problemsByFile(listed, stop);
  assert.equal(after.byFile.get("b.pdf").length, 1, "not marked twice");
  assert.equal(marker(after.byFile.get("c.pdf")), "2 problems");
  assert.deepEqual(after.unfiled.map((line) => line.name), ["The batch stopped."]);
  assert.equal(after.byFile.has("a.pdf"), false);
});
