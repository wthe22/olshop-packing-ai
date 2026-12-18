// Settings' *Version support* rows: each stored file in the program's order, with the version the
// changelog's record names for it, and the older schemas the program migrates with the versions that
// saved them.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { versionSupport } from "../src/lib/versionSupport.ts";

// A changelog of three test builds; `3.1` came with the newest but one.
const changelog = (raise) =>
  [
    "# Changelog",
    "",
    "- `day.toml` 3 since 0.8.0",
    `- \`day.toml\` 3.1 since ${raise}`,
    "- `orders.csv` 2 since 0.9.0-beta.4",
    "",
    "## 0.9.0-beta.5 — 2026-12-10",
    "",
    "### Settings",
    "- [Fixed] One",
    "",
    "## 0.9.0-beta.4 — 2026-12-10",
    "",
    "### Settings",
    "- [Fixed] Two",
    "",
    "## 0.9.0-beta.3 — 2026-12-09",
    "",
    "### Settings",
    "- [Fixed] Three",
  ].join("\n");

const schemas = [
  { file: "orders.csv", schema: "2.1", migrates: [] },
  { file: "day.toml", schema: "3.1", migrates: ["3.0"] },
];

test("each file takes the version that raised its major number last; a file the record lacks is an error", () => {
  const [orders, day] = versionSupport(schemas, changelog("0.9.0-beta.4"));
  assert.deepEqual(orders, { file: "orders.csv", schema: "2.1", since: "0.9.0-beta.4", migrates: [] });
  assert.equal(day.since, "0.8.0");
  assert.throws(
    () => versionSupport([{ file: "parser.toml", schema: "1.0", migrates: [] }], changelog("0.9.0-beta.4")),
    /no line for parser\.toml/,
  );
});

test("an older schema runs from its raise to the build before the next one", () => {
  const [, day] = versionSupport(schemas, changelog("0.9.0-beta.4"));
  assert.deepEqual(day.migrates, [{ schema: "3.0", from: "0.8.0", to: "0.9.0-beta.3" }]);
});

test("an older major number runs from the record's floor, 0.8.0, to the build before its replacement", () => {
  const [orders] = versionSupport([{ file: "orders.csv", schema: "2.0", migrates: ["1.0"] }], changelog("0.9.0-beta.4"));
  assert.deepEqual(orders.migrates, [{ schema: "1.0", from: "0.8.0", to: "0.9.0-beta.3" }]);
});

test("a schema replaced by the changelog's first release was saved by the release the record names", () => {
  const release = changelog("0.9.0").replace("## 0.9.0-beta.5", "## 0.9.0").split("\n## 0.9.0-beta.4")[0];
  const [, day] = versionSupport(schemas, release);
  assert.deepEqual(day.migrates, [{ schema: "3.0", from: "0.8.0", to: "0.8.0" }]);
});

test("an older major number's raised minor numbers keep the versions their lines name", () => {
  const text = changelog("0.9.0-beta.4").replace("- `day.toml` 3 since 0.8.0", "- `day.toml` 4 since 0.9.0-beta.5");
  const [day] = versionSupport([{ file: "day.toml", schema: "4.0", migrates: ["3.0", "3.1"] }], text);
  assert.deepEqual(day.migrates, [
    { schema: "3.0", from: "0.8.0", to: "0.9.0-beta.3" },
    { schema: "3.1", from: "0.9.0-beta.4", to: "0.9.0-beta.4" },
  ]);
});

test("a migrated schema whose next raise the record lacks is an error", () => {
  const two = [{ file: "day.toml", schema: "3.2", migrates: ["3.0", "3.1"] }];
  assert.throws(() => versionSupport(two, changelog("0.9.0-beta.4")), /no line for day\.toml 3\.2/);
});
