// @vitest-environment jsdom
// The changelog page drawn from `app/CHANGELOG.md`: the legend, each build of the running minor
// version as a card with its date, *This version* on the running build only, its pages as headings,
// each change's kind before its headline, and a file's name as code. No back end is called.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { render, screen, within } from "@testing-library/svelte";

const { default: ChangelogScreen } = await import("../src/lib/ChangelogScreen.svelte");
const { parseChangelog, changesSince, minorOf } = await import("../src/lib/changelog.ts");
const { texts } = await import("../src/texts.ts");

const { default: changelogText } = await import("../CHANGELOG.md?raw");
const releases = parseChangelog(changelogText);
const words = texts.settings;

test("each build is a card: the running one marked, its pages as headings, each change's kind and headline", () => {
  const running = releases[0];
  render(ChangelogScreen, { version: `v${running.version}` });
  const shown = changesSince(releases, running.version);
  const cards = screen.getAllByRole("region");
  assert.equal(cards.length, shown.length, "one card a build of the minor version");

  const newest = within(screen.getByRole("region", { name: `v${running.version}` }));
  assert.ok(newest.getByText(words.thisVersion));
  const areas = newest.getAllByRole("heading", { level: 4 }).map((heading) => heading.textContent);
  assert.deepEqual(areas, running.sections.map((section) => section.area));
  const first = running.sections[0].changes[0];
  const row = newest.getByText(first.title, { exact: false }).closest("li");
  assert.equal(row.querySelector(".tag").textContent, first.kind, "the kind stands before the headline");
});

test("a build other than the running one is not marked", () => {
  const newest = releases[0];
  render(ChangelogScreen, { version: `v${minorOf(newest.version)}.99` });
  const card = within(screen.getByRole("region", { name: `v${newest.version}` }));
  assert.equal(card.queryByText(words.thisVersion), null, "only the running build is marked");
});

test("the legend says what Migration, To do and each kind mean; a file's name in backticks is drawn as code", () => {
  render(ChangelogScreen, { version: "v0.9.0-alpha.13" });
  const legend = within(screen.getByRole("list", { name: words.legend }));
  const items = legend.getAllByRole("listitem").map((item) => item.textContent.replace(/\s+/g, " ").trim());
  assert.deepEqual(items, [
    `Migration ${words.migrationHint}`,
    `To do ${words.toDoHint}`,
    ...Object.entries(words.kindHints).map(([kind, hint]) => `${kind} ${hint}`),
  ]);
  const codes = [...document.querySelectorAll("code")].map((code) => code.textContent);
  assert.ok(codes.includes("config.toml"), codes.join(", "));
});

test("a version with no entries says so", () => {
  render(ChangelogScreen, { version: "0.7.0" });
  assert.ok(screen.getByText(words.noChanges));
});
