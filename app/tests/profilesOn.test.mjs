// The logo question's buttons on Check data, from the parse rules: each label profile that is on,
// then each courier with no profile at all, under *Default*, the profile its answer makes. A courier
// whose profiles are all off gets none: *Try disabled profiles* finds those.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { profilesOn } = await import("../src/lib/api/parseRules.ts");

const profile = (name, courier_code, enabled = true) => ({ name, courier_code, enabled });

test("the profiles that are on, then each courier with none under Default; one with every profile off gets none", () => {
  const rules = {
    couriers: [
      { code: "jnt", name: "J&T Express" },
      { code: "grab", name: "Grab" },
      { code: "kilat", name: "Kurir Kilat" },
    ],
    profiles: [profile("Default", "jnt"), profile("Old", "jnt", false), profile("Test", "kilat", false)],
  };
  assert.deepEqual(profilesOn(rules), [
    { courier: "jnt", courier_name: "J&T Express", name: "Default" },
    { courier: "grab", courier_name: "Grab", name: "Default" },
  ]);
});
