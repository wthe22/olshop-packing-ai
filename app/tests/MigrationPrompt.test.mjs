// @vitest-environment jsdom
// The start's question about dates an older version saved, drawn and pressed (start.md, *Older
// dates*): a line why and a general note, *Details* closed at first and opened with what changes and
// the dates, **Migrate** and **Open in Read-only** handed to the shell, the progress line while the
// dates are written, and the reasons of the dates a migration left, shown at once. Rules files of an
// older format are asked about in the same card, alone or with dates, their old file kept.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";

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
  assert.ok(screen.getByText(words.title(2, null)));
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
  assert.ok(screen.getByText("1 date is in an older format"));
  assert.ok(screen.getByText(words.why(1)));
});

test("Migrate and Open in Read-only are handed to the shell, and wait while it works", async () => {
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
});

const PARSER = { schema: "1.0", to: "2.0", backup: "parser 1.0.toml", reason: null };

test("parse rules of an older format are asked about alone, their old file kept", async () => {
  draw({ migration: { to: "3.1", files: [], parser: PARSER } });
  assert.ok(screen.getByText("The parse rules are in an older format"));
  assert.ok(
    screen.getByText("The parse rules were saved by an older version. Migrate them to use them in this version."),
  );
  assert.ok(screen.getByText(words.note(0, "The parse rules")));
  await fireEvent.click(details());
  assert.ok(screen.getByText(words.rules));
  assert.ok(screen.getByText("parser.toml"));
  assert.ok(screen.getByText(words.fromTo("1.0", "2.0")));
  assert.ok(screen.getByText("The old parser.toml is kept as parser 1.0.toml"));
  assert.equal(screen.queryByText(words.dates), null, "no date, no dates");
});

test("parse rules and dates are asked about together; what a migration left of each says why", () => {
  draw({ migration: { to: "3.1", files: files("2026-10-07"), parser: PARSER } });
  assert.ok(screen.getByText("Some files are in an older format"));
  assert.ok(
    screen.getByText("The parse rules and 1 date were saved by an older version. Migrate them to use them in this version."),
  );
  cleanup();

  draw({ attempted: true, migration: { to: "3.1", files: [], parser: { ...PARSER, reason: "parser.toml line 9: bad" } } });
  assert.ok(screen.getByText("The parse rules could not be migrated and stay as they are."));
  assert.ok(screen.getByText("parser.toml line 9: bad"));
  assert.equal(details().getAttribute("aria-expanded"), "true");
});

const CONFIG = { schema: "1.0", to: "2.0", backup: "config 1.0.toml", reason: null };

test("sort rules of an older format are named with the parse rules, each file in its own row", async () => {
  draw({ migration: { to: "4.0", files: [], parser: PARSER, config: CONFIG } });
  assert.ok(screen.getByText("The parse rules and the sort rules are in an older format"));
  await fireEvent.click(details());
  assert.ok(screen.getByText("parser.toml"));
  assert.ok(screen.getByText("config.toml"));
  assert.ok(screen.getByText("The sort rules are written in a new format. Orders still go to the same groups."));
  assert.ok(screen.getByText("The old config.toml is kept as config 1.0.toml"));
  const movedSetting = "The Delete output PDFs setting moves to app.toml";
  assert.ok(screen.getByText(movedSetting));
  cleanup();

  // A 2.0 file has no such setting; with dates of 4.0, what changes in them is said too.
  const later = { schema: "2.0", to: "3.0", backup: "config 2.0.toml", reason: null };
  const saved = [{ date: "2026-10-07", schema: "4.0", reason: null }];
  draw({ migration: { to: "4.1", files: saved, parser: null, config: later } });
  await fireEvent.click(details());
  assert.equal(screen.queryByText(movedSetting), null);
  for (const line of words.changes["4.1"]) assert.ok(screen.getByText(line), line);
  cleanup();

  draw({ attempted: true, migration: { to: "4.0", files: [], config: { ...CONFIG, reason: "config.toml line 9: bad" } } });
  assert.ok(screen.getByText("The sort rules could not be migrated and stay as they are."));
  assert.ok(screen.getByText("config.toml line 9: bad"));
  cleanup();

  draw({ migration: { to: "4.0", files: files("2026-10-07", "2026-10-08"), parser: PARSER, config: CONFIG } });
  assert.ok(screen.getByText(/^The parse rules, the sort rules and 2 dates were saved by an older version\./));
});
