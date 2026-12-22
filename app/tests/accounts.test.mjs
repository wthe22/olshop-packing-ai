// The pure choices that follow from the accounts: the shop prompt's answer, the Day summary menu, the
// Account box's value. No window opens and nothing is written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { texts } from "../src/texts.ts";

const { accountRows, canContinue, choiceOf, listOf, shopAnswer, valueOf } = await import(
  "../src/lib/shopPrompt.ts"
);
const { accountsOf } = await import("../src/lib/dayAccounts.ts");
const { accountValue } = await import("../src/lib/conditions.ts");

test("the account question needs an account on every row and answers by row", () => {
  const view = {
    accounts: ["Toko Alfa"],
    shops: [
      { name: "Toko Gamma", orders: 12 },
      { name: "Toko Delta", orders: 2 },
    ],
  };
  const rows = accountRows(view);
  const [gamma, delta] = rows;
  assert.deepEqual(gamma.choice, { kind: "none" }, "with accounts a shop starts unanswered");
  assert.equal(valueOf(rows, delta), "");
  assert.equal(canContinue(rows), false);

  gamma.choice = choiceOf(gamma, "new");
  assert.deepEqual(gamma.choice, { kind: "new", name: "Toko Gamma" }, "a new account starts on the shop name");
  assert.deepEqual(
    listOf(rows, delta, view.accounts).map((entry) => entry.text),
    ["Toko Alfa", "New: Toko Gamma", "New account"],
    "another row's new account is offered",
  );
  delta.choice = choiceOf(delta, "as:shop:Toko Gamma");
  assert.equal(valueOf(rows, delta), "as:shop:Toko Gamma", "a row follows to another row's new account");
  assert.equal(canContinue(rows), true);
  assert.deepEqual(shopAnswer(rows), {
    shops: [
      { read: "Toko Gamma", shop: "Toko Gamma", account: { new: "Toko Gamma" } },
      { read: "Toko Delta", shop: "Toko Delta", account: { listed: "Toko Gamma" } },
    ],
  });

  gamma.choice = { kind: "new", name: "  " };
  assert.equal(canContinue(rows), false, "a new account needs a name");
  gamma.choice = choiceOf(gamma, "listed:Toko Alfa");
  delta.shop = " Delta ";
  assert.deepEqual(shopAnswer(rows), {
    shops: [
      { read: "Toko Gamma", shop: "Toko Gamma", account: { listed: "Toko Alfa" } },
      { read: "Toko Delta", shop: "Delta", account: { listed: "Toko Alfa" } },
    ],
  }, "a shop typed in place of the name read is answered as typed, the row still known by the name read");
  assert.deepEqual(choiceOf(delta, "new"), { kind: "new", name: "Delta" }, "a new account starts on the shop typed");
  delta.shop = "  ";
  assert.equal(canContinue(rows), false, "a row needs a shop");

  const fresh = accountRows({ ...view, accounts: [] });
  assert.deepEqual(fresh[0].choice, { kind: "new", name: "Toko Gamma" }, "no account yet: a new one");
});

test("the accounts of a date are counted over its batches, most orders first", () => {
  const batch = (...accounts) => ({ accounts: accounts.map(([account, orders]) => ({ account, orders })) });
  const one = [batch(["Toko Alfa", 5]), batch(["Toko Alfa", 3])];
  const several = [batch(["Toko Alfa", 5], ["Toko Beta", 4]), batch(["Toko Beta", 3])];
  assert.deepEqual(accountsOf(one), ["Toko Alfa"]);
  assert.equal(accountsOf(one).length > 1, false, "one account: a plain button");
  assert.deepEqual(accountsOf(several), ["Toko Beta", "Toko Alfa"], "most orders first");
  assert.equal(accountsOf(several).length > 1, true, "several accounts: a menu");
  assert.deepEqual(accountsOf([]), []);
  assert.equal(
    texts.day.batchAccounts(several[0].accounts.length) + " | " + texts.day.batchAccounts(one[0].accounts.length),
    "2 accounts | 1 account",
  );
});

test("Account equals picks a listed account, other operators keep the typed text", () => {
  const accounts = ["Toko Alfa", "Toko Beta"];
  assert.equal(accountValue("beta", "equals", accounts), "Toko Beta");
  assert.equal(accountValue("zzz", "equals", accounts), "Toko Alfa", "no match: the first account");
  assert.equal(accountValue("Toko Beta", "equals", accounts), "Toko Beta");
  assert.equal(accountValue("Toko Beta", "contains", accounts), "Toko Beta");
  assert.equal(accountValue("beta", "equals", []), "beta", "no list: typed text");
});
