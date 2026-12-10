// @vitest-environment jsdom
// The start's question about dates an older version saved, drawn and pressed (start.md, *Older
// dates*): a line why and a general note, *Details* closed at first and opened with what changes and
// the dates, **Migrate** and **Open read-only** handed to the shell, the progress line while the
// dates are written, and the reasons of the dates a migration left, shown at once.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen } from "@testing-library/svelte";

const { default: MigrationPrompt } = await import("../src/lib/MigrationPrompt.svelte");
const { startTexts } = await import("../src/startTexts.ts");
const { formatDay } = await import("../src/dates.ts");

const words = startTexts.migration;

const files = (...dates) => dates.map((date) => ({ date, schema: "3.0", reason: null }));

function draw(props = {}) {
  const pressed = [];
  render(MigrationPrompt, {
    version: "v0.9.0-rc.1",
    migration: { to: "3.1", files: files("2026-10-07", "2026-10-08") },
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

const details = () => screen.getByRole("button", { name: words.details });

test("it asks in a line with a general note, the details closed", () => {
  draw();
  assert.ok(screen.getByText(words.title));
  assert.ok(screen.getByText(words.why(2)));
  assert.ok(screen.getByText(words.note(2)));
  assert.equal(details().getAttribute("aria-expanded"), "false");
  assert.equal(screen.queryByText(formatDay("2026-10-07")), null);
  assert.equal(screen.queryByText(words.whatChanges), null);
});

test("Details shows what changes in plain words and each date with its versions", async () => {
  draw();
  await fireEvent.click(details());
  assert.equal(details().getAttribute("aria-expanded"), "true");
  assert.ok(screen.getByText(words.whatChanges));
  assert.ok(screen.getByText(words.changes["3.1"][0]));
  assert.ok(screen.getByText(formatDay("2026-10-07")));
  assert.ok(screen.getByText(formatDay("2026-10-08")));
  assert.equal(screen.getAllByText(words.fromTo("3.0", "3.1")).length, 2);
  await fireEvent.click(details());
  assert.equal(screen.queryByText(words.whatChanges), null);
});

test("a single date reads in the singular", () => {
  draw({ migration: { to: "3.1", files: files("2026-10-07") } });
  assert.ok(screen.getByText(words.why(1)));
  assert.match(words.why(1), /^1 date was saved/);
  assert.match(words.note(1), /change it\.$/);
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

test("after a migration that left dates, the details are open and each shows why", () => {
  draw({
    attempted: true,
    migration: {
      to: "3.1",
      files: [{ date: "2026-10-08", schema: "3.0", reason: "orders.csv was changed outside the program" }],
    },
  });
  assert.ok(screen.getByText(words.left(1)));
  assert.equal(details().getAttribute("aria-expanded"), "true");
  assert.ok(screen.getByText("orders.csv was changed outside the program"));
  assert.equal(screen.queryByText(words.why(1)), null);
  assert.match(words.left(2), /^2 dates could not be migrated and stay as they are\.$/);
});
