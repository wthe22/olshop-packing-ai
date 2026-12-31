// @vitest-environment jsdom
// The Summary screen's Save to PDF, against a faked back end.
//
// Run in `app/`: `npm test`.

import { test, vi } from "vitest";
import assert from "node:assert/strict";
import { render, screen } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";
import { dayOverview } from "./fixtures.ts";

// jsdom lays nothing out: the bar keeps its height of zero.
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const { default: SummaryScreen } = await import("../src/lib/SummaryScreen.svelte");
const { texts } = await import("../src/texts.ts");

test("Save to PDF is grey while labels are read, says why, and comes back when the read ends", async () => {
  useBackend({
    summary_view: () => ({ title: "", counts: "", totals: { batches: 1, orders: 1, units: 1, groups: 1 }, parts: [] }),
  });
  const { rerender } = render(SummaryScreen, {
    day: "2026-10-07",
    today: "2026-10-07",
    overview: dayOverview([]),
    batch: null,
    writing: false,
    readsLabels: true,
    onSave: async () => null,
    onBack: () => {},
  });
  const save = screen.getByRole("button", { name: texts.summary.save });
  assert.deepEqual([save.disabled, save.title], [true, texts.summary.saveWaits]);
  await rerender({ readsLabels: false });
  await vi.waitFor(() => assert.equal(save.disabled, false));
  assert.equal(save.title, "");
});
