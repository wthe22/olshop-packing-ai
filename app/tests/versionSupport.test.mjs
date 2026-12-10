// Settings' *Version support* rows: each stored file in the program's order, with the version the
// changelog's record names for it.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { versionSupport } from "../src/lib/versionSupport.ts";

const record = [
  { file: "day.toml", major: 3, since: "0.8.0" },
  { file: "orders.csv", major: 2, since: "0.9.0-beta.4" },
];

test("each file takes the version that raised its major number last; a file the record lacks is an error", () => {
  const schemas = [
    { file: "orders.csv", schema: "2.1" },
    { file: "day.toml", schema: "3.1" },
  ];
  assert.deepEqual(versionSupport(schemas, record), [
    { file: "orders.csv", schema: "2.1", since: "0.9.0-beta.4" },
    { file: "day.toml", schema: "3.1", since: "0.8.0" },
  ]);
  assert.throws(() => versionSupport([{ file: "parser.toml", schema: "1.0" }], record), /no line for parser\.toml/);
});
