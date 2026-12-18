// The New courier form's help (courierForm.ts): its ID drafted from its name and checked, the
// tracking-ID form drafted from the tracking ID found on the label, and whether a form typed fits it.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

const { codeFault, draftCode, draftForm, fits } = await import("../src/lib/courierForm.ts");

test("an ID is drafted from the name: lower case, a - for each run of other signs, a number past those taken", () => {
  const cases = [
    ["J&T Express", [], "j-t-express"],
    ["  Lion  Parcel! ", [], "lion-parcel"],
    ["SPX", ["spx"], "spx-2"],
    ["SPX", ["spx", "spx-2"], "spx-3"],
    ["—", [], ""],
  ];
  for (const [name, taken, code] of cases) assert.equal(draftCode(name, taken), code, name);
});

test("an ID typed is wrong with a sign the file does not take, or while another courier has it", () => {
  assert.equal(codeFault("lion-2", ["lion"]), null);
  assert.equal(codeFault("lion", ["lion"]), "taken");
  assert.equal(codeFault("Lion", []), "signs");
  assert.equal(codeFault("j&t", []), "signs");
  assert.equal(codeFault("", []), null, "said nothing until typed");
});

test("a draft keeps the letters an ID starts with, counts its digits, then what differs, and escapes other signs", () => {
  const cases = [
    ["TG0000001234", "TG\\d{10}"],
    ["JY0000001234", "JY\\d{10}"],
    ["SPXID00000000001A", "SPXID\\d{11}[A-Z]"],
    ["260000ABCD1EFG", "\\d{6}[0-9A-Z]{8}"],
    ["00TA", "\\d{2}[A-Z]{2}"],
    ["TSA-00000000001", "TSA-\\d{11}"],
    ["A.B1", "A\\.B\\d"],
    ["000000001234", "\\d{12}"],
    ["ab12cd", "ab\\d{2}[A-Za-z]{2}"],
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
