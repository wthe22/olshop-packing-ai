// The Sort rule list of the Plan screen, and what a read that stopped says. Pure logic; no window opens
// and nothing is read.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { ruleChoices } = await import("../src/lib/planFlow.ts");

test("the Sort rule list offers the rules that are on, and a Custom plan's name first", () => {
  const rules = ["default", "harian"];
  assert.deepEqual(ruleChoices({ sort_rule: "harian", rules }), rules);
  assert.deepEqual(ruleChoices({ sort_rule: "Custom - Batch 3", rules }), ["Custom - Batch 3", ...rules]);
});

test("a read's stop names its files; any other failure is a stop about no one file", async () => {
  const { readStopOf } = await import("../src/lib/api/batch.ts");
  const stop = { problems: [{ path: "C:/labels/labels (3).pdf", kind: "locked" }], rules: null };
  assert.deepEqual(readStopOf(stop), stop);
  assert.deepEqual(readStopOf("the reading task stopped"), {
    problems: [{ path: null, kind: "other", message: "the reading task stopped" }],
    rules: null,
  });
});
