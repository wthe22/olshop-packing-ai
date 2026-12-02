// @vitest-environment jsdom
// The start's question about dates an older version saved, drawn and pressed (start.md, *Older
// dates*): each file named, **Migrate** and **Open read-only** handed to the shell, the progress
// line while the dates are written and the reasons of the files a migration left.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

const { default: MigrationPrompt } = await import("../src/lib/MigrationPrompt.svelte");
const { startTexts } = await import("../src/startTexts.ts");

const words = startTexts.migration;

const files = (...names) => names.map((file) => ({ file, schema: "3.0", reason: null }));

function draw(props = {}) {
  const pressed = [];
  render(MigrationPrompt, {
    version: "v0.9.0-alpha.7",
    migration: { to: "3.1", files: files("2026-10-07\day.toml", "2026-10-08\day.toml") },
    busy: false,
    progress: null,
    attempted: false,
    error: null,
    onMigrate: () => pressed.push("migrate"),
    onReadOnly: () => pressed.push("readOnly"),
    ...props,
  });
  return pressed;
}

test("it names every file and says what migrating does, in a line", () => {
  draw();
  assert.ok(screen.getByText(words.title));
  assert.ok(screen.getByText(words.why(2)));
  assert.ok(screen.getByText("2026-10-07\day.toml"));
  assert.ok(screen.getByText("2026-10-08\day.toml"));
  assert.ok(screen.getByText(words.readOnlyHint));
});

test("a single date reads in the singular", () => {
  draw({ migration: { to: "3.1", files: files("2026-10-07\day.toml") } });
  assert.ok(screen.getByText(words.why(1)));
  assert.match(words.why(1), /^1 date was saved/);
});

test("Migrate and Open read-only are handed to the shell, and wait while it works", async () => {
  const pressed = draw();
  await fireEvent.click(screen.getByRole("button", { name: words.migrate }));
  await fireEvent.click(screen.getByRole("button", { name: words.readOnly }));
  assert.deepEqual(pressed, ["migrate", "readOnly"]);
});

test("while the dates are written both buttons are off and the progress shows", () => {
  draw({ busy: true, progress: words.progress(12, 300) });
  assert.equal(screen.getByRole("button", { name: words.migrate }).disabled, true);
  assert.equal(screen.getByRole("button", { name: words.readOnly }).disabled, true);
  assert.ok(screen.getByText("Migrating dates: 12 of 300"));
});

test("after a migration that left files, each shows why", () => {
  draw({
    attempted: true,
    migration: {
      to: "3.1",
      files: [{ file: "2026-10-08\day.toml", schema: "3.0", reason: "orders.csv was changed outside the program" }],
    },
  });
  assert.ok(screen.getByText(words.left(1)));
  assert.ok(screen.getByText("orders.csv was changed outside the program"));
  assert.equal(screen.queryByText(words.why(1)), null);
});
