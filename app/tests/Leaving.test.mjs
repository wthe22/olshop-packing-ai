// @vitest-environment jsdom
// What closes a screen that opens over the current one asks first while its changes are not saved; and an
// error stands over everything until its × or the next action.
//
// Run in `app/`: `npm test`.

import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { Shell, backend } from "./shellKit.mjs";

const { default: ErrorBar } = await import("../src/lib/ErrorBar.svelte");
const { default: Overlays } = await import("../src/lib/Overlays.svelte");
const { askBefore, mayClose } = await import("../src/lib/leaving.ts");
const { texts } = await import("../src/texts.ts");

// The page of tabs measures its bar, which jsdom does not draw.
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

test("a screen with unsaved changes says whether it may close, and only while it is open", async () => {
  assert.equal(await mayClose(), true);
  const stop = askBefore(async () => false);
  assert.equal(await mayClose(), false);
  stop();
  assert.equal(await mayClose(), true);
});

test("Esc over a form with unsaved changes keeps it open when the owner says no", async () => {
  useBackend(backend({ rules_list: () => ({ rules: [], text: "", couriers: [], draft_rule: null }) }));
  const shell = new Shell();
  shell.overlay = "parse-rules";
  render(Overlays, { shell });
  const answers = [false, true];
  const stop = askBefore(async () => answers.shift());
  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(shell.overlay, "parse-rules");
  await fireEvent.keyDown(window, { key: "Escape" });
  await waitFor(() => assert.equal(shell.overlay, null));
  stop();
});

test("an error is an alert with its own ×", async () => {
  let closed = 0;
  const view = render(ErrorBar, { error: "a.pdf is open in another program.", onClose: () => (closed += 1) });
  assert.ok(screen.getByRole("alert").textContent.includes("a.pdf is open"));
  await fireEvent.click(screen.getByRole("button", { name: texts.nav.close }));
  assert.equal(closed, 1);
  await view.rerender({ error: null });
  assert.equal(screen.queryByRole("alert"), null);
});
