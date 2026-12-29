// @vitest-environment jsdom
// The tables of a read's findings and of its copies left out draw their rows in steps, the next as the
// list is scrolled near the end, so a batch read twice opens its table at once. No back end is called.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";

const { default: LeftOutTable } = await import("../src/lib/LeftOutTable.svelte");
const { default: FindingTable } = await import("../src/lib/FindingTable.svelte");

let scrollNear = () => {};
globalThis.IntersectionObserver = class {
  constructor(told) {
    scrollNear = () => told([{ isIntersecting: true }]);
  }
  observe() {}
  disconnect() {}
};

const many = (n, of) => Array.from({ length: n }, (_, i) => of(`5800000000000${String(i).padStart(5, "0")}`));
const rows = () => screen.getAllByRole("row").length - 1;

async function stepped(component, props) {
  render(component, { props });
  const seen = [rows()];
  scrollNear();
  await tick();
  seen.push(rows());
  scrollNear();
  await tick();
  seen.push(rows());
  cleanup();
  return seen;
}

test("the copies left out and a finding's lines come a hundred at a time", async () => {
  const copies = many(230, (order_id) => ({
    order_id,
    file: "labels.pdf",
    start: 1,
    end: 1,
    kept: null,
    gone: false,
  }));
  assert.deepEqual(await stepped(LeftOutTable, { copies }), [100, 200, 230]);
  const lines = many(230, (order) => ({ order, file: "labels.pdf", input: 0, pages: "1", firstPage: 1, detail: null }));
  assert.deepEqual(await stepped(FindingTable, { kind: "no_slip", lines }), [100, 200, 230]);
});
