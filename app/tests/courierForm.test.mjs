// The New courier form's help (courierForm.ts): the tracking-ID form drafted from the tracking ID
// found on the label, and whether a form typed fits it.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { draftForm, fits } = await import("../src/lib/courierForm.ts");

test("a draft keeps the letters, counts each run of digits and escapes other signs", () => {
  const cases = [
    ["TG0000001234", "TG\\d{10}"],
    ["JY0000001234", "JY\\d{10}"],
    ["SPXID00000000001A", "SPXID\\d{11}A"],
    ["TSA-00000000001", "TSA-\\d{11}"],
    ["A.B1", "A\\.B\\d"],
    ["000000001234", "\\d{12}"],
  ];
  for (const [token, form] of cases) assert.equal(draftForm(token), form, token);
});

test("a form fits the whole tracking ID or not; a form that is no regex says so", () => {
  const cases = [
    ["TG\\d{10}", "TG0000001234", true],
    ["TG\\d{10}", "TG00000012345", false],
    ["\\d{10}", "TG0000001234", false],
    ["JY|JX", "JX", true],
    ["TG\\d{10", "TG0000001234", null],
    ["(", "TG0000001234", null],
  ];
  for (const [form, token, fit] of cases) assert.equal(fits(form, token), fit, `${form} ${token}`);
});
