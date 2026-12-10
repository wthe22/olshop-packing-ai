// What the start's migration card says a migration changes: the plain lines of every `day.toml`
// schema above the oldest date's, up to the one this version writes; and a line for every schema
// this version can migrate to.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { migrationChanges } from "../src/lib/migrationChanges.ts";
import { startTexts } from "../src/startTexts.ts";

const changes = startTexts.migration.changes;
const migration = (to, ...schemas) => ({ to, files: schemas.map((schema) => ({ date: "2026-10-07", schema, reason: null })) });

test("a migration lists the changes above its oldest date's schema, up to its own", () => {
  assert.deepEqual(migrationChanges(migration("3.1", "3.0")), changes["3.1"]);
  assert.deepEqual(migrationChanges(migration("3.1", "3.1", "3.0")), changes["3.1"]);
  assert.deepEqual(migrationChanges(migration("3.1", "3.1")), []);
  assert.deepEqual(migrationChanges(migration("3.1")), [], "no date, no change");
});

test("every Y of the day.toml schema this version writes has its plain line", () => {
  const code = readFileSync(new URL("../../crates/store/src/day/day_toml.rs", import.meta.url), "utf8");
  const [, major, minor] = /const DAY_TOML_SCHEMA: Schema = Schema::new\((\d+), (\d+)\)/.exec(code);
  for (let y = 1; y <= Number(minor); y += 1) {
    const lines = changes[`${major}.${y}`];
    assert.ok(lines?.length > 0, `day.toml ${major}.${y} has a line in startTexts.migration.changes`);
  }
});
