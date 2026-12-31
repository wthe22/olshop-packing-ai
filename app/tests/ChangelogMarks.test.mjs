// @vitest-environment jsdom
// The changelog page's marks, drawn from a made-up changelog: a Migration version's chip and its
// warning line naming the version before, a version that no longer opens older data, and *Action
// needed* after a change's headline. No back end is called.
//
// Run in `app/`: `npm test`.

import { test, vi } from "vitest";
import assert from "node:assert/strict";
import { render, screen, within } from "@testing-library/svelte";

vi.mock("../CHANGELOG.md?raw", () => ({
  default: [
    "## 0.9.0-beta.3 — 2026-12-10",
    "Migration",
    "",
    "### Data files",
    "- [Changed] `day.toml` is schema 4.0",
    "",
    "## 0.9.0-beta.2 — 2026-12-09",
    "No longer opens 0.8.0-beta.4 and older",
    "",
    "### Start",
    "- [New, To do] Choose the data folder again",
  ].join("\n"),
}));

const { default: ChangelogScreen } = await import("../src/lib/ChangelogScreen.svelte");
const { texts } = await import("../src/texts.ts");
const words = texts.settings;

test("a Migration version has its chip and a warning naming the version before; Action needed follows its headline", () => {
  render(ChangelogScreen, { version: "v0.9.0-beta.3" });

  const marked = within(screen.getByRole("region", { name: "v0.9.0-beta.3" }));
  assert.ok(marked.getByText("Migration", { selector: "header .tag" }));
  assert.ok(marked.getByText(words.migrationLine("0.9.0-beta.2")));
  assert.ok(marked.getByText(words.migrationAdvice));

  const before = within(screen.getByRole("region", { name: "v0.9.0-beta.2" }));
  assert.equal(before.queryByText("Migration", { selector: "header .tag" }), null, "no chip for older data");
  assert.ok(before.getByText(words.droppedLine("0.8.0-beta.4")));
  const title = before.getByText("Choose the data folder again", { exact: false });
  assert.equal(title.querySelector(".tag")?.textContent, words.toDo);
});
