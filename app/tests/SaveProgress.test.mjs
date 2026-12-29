// @vitest-environment jsdom
// The bar of a save: it stands for the part done where a stage has parts, and moves where it has none.

import { test } from "vitest";
import assert from "node:assert/strict";
import { render } from "@testing-library/svelte";
import SaveProgress from "../src/lib/SaveProgress.svelte";

const barOf = (progress) => {
  const props = { saving: true, progress, findings: null, onSaveAnyway: () => {}, onCancel: () => {} };
  const { container, unmount } = render(SaveProgress, { props });
  const value = container.querySelector("progress").getAttribute("value");
  unmount();
  return value;
};

test("a stage of several files shows how many are done; one with no parts never stands empty", () => {
  assert.equal(barOf({ stage: "Writing", page: 1, pages: 3 }), "1");
  assert.equal(barOf({ stage: "Verifying", page: 0, pages: 1 }), null);
  assert.equal(barOf(null), null);
});
