// @vitest-environment jsdom
// The title bar drawn: the daily screens as buttons, the others in the menu under *More*, which a choice closes.
//
// Run in `app/`: `npm test`.

import { fireEvent, render, screen } from "@testing-library/svelte";
import { test } from "vitest";
import assert from "node:assert/strict";

const { default: Frame } = await import("../src/lib/Frame.svelte");
const { texts } = await import("../src/texts.ts");

const entries = () => screen.queryAllByRole("menuitem").map((item) => item.textContent.trim());

test("a screen opens from the bar or from the menu, and choosing closes the menu", async () => {
  const opened = [];
  render(Frame, {
    overlay: null,
    version: "v0.1",
    onTogglePanel: assert.fail,
    onNavigate: (id) => opened.push(id),
  });
  assert.deepEqual(entries(), []);
  await fireEvent.click(screen.getByRole("button", { name: texts.nav.search }));
  const more = screen.getByRole("button", { name: texts.nav.more });
  await fireEvent.click(more);
  assert.deepEqual(entries(), [texts.nav.shops, texts.nav.sortRules, texts.nav.parseRules, texts.nav.settings]);
  await fireEvent.click(screen.getByRole("menuitem", { name: texts.nav.settings }));
  assert.deepEqual([opened, entries()], [["search", "settings"], []]);
  await fireEvent.click(more);
  await fireEvent.keyDown(document, { key: "Escape" });
  assert.deepEqual(entries(), []);
});
