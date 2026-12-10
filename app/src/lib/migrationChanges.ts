// What a migration changes, in plain words: the lines of every schema of `day.toml` above the oldest
// listed date's, up to the one this version writes.

import { startTexts } from "../startTexts";
import type { Migration } from "./api/start";

// `[3, 1]` of `3.1`.
const parts = (schema: string) => schema.split(".").map(Number);

// Whether schema `a` comes after `b`.
function after(a: string, b: string): boolean {
  const [x, y] = [parts(a), parts(b)];
  return x[0] > y[0] || (x[0] === y[0] && x[1] > y[1]);
}

// Oldest schema first, in the order the texts list them.
export function migrationChanges(migration: Migration): string[] {
  const oldest = migration.files
    .map((file) => file.schema)
    .reduce((a, b) => (after(a, b) ? b : a), migration.to);
  return Object.entries(startTexts.migration.changes)
    .filter(([schema]) => after(schema, oldest) && !after(schema, migration.to))
    .flatMap(([, lines]) => lines);
}
