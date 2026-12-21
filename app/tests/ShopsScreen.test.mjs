// @vitest-environment jsdom
// The Shops page drawn and pressed: the accounts typed in place and written by one Save, a rename, a new
// account, a shop moved, what stands under a wrong box, a delete asked at Save, the separators with their
// spaces, a tab left with unsaved changes, and read-only. The back end is faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { afterEach, beforeEach, test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

import { answerQuestions } from "./answers.mjs";
import { useBackend } from "./backend.mjs";

const { default: ShopsScreen } = await import("../src/lib/ShopsScreen.svelte");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { texts } = await import("../src/texts.ts");

const t = texts.shopsPage;
const foot = texts.parseRules;
const SAVE = texts.couriers.save;
const alfa = { name: "Toko Alfa", shops: ["Toko Alfa", "Toko Alfa Official"] };
const beta = { name: "Toko Beta", shops: ["Toko Beta"] };

let yes;
let asked;
beforeEach(() => {
  yes = true;
  asked = answerQuestions(() => yes);
});
afterEach(() => {
  access.readOnly = false;
});

// The page over a back end that keeps what is written; `followed` counts what the screen under it is told.
async function draw(accounts = [alfa, beta], commands = {}) {
  let now = accounts;
  let separators = [" | "];
  const seen = { followed: 0 };
  seen.calls = useBackend({
    accounts_list: () => now,
    accounts_save: ({ edits, deleted }) => {
      const kept = now.filter((one) => !deleted.includes(one.name));
      const plain = ({ name, shops }) => ({ name, shops });
      now = kept.map((one) => plain(edits.find((edit) => edit.was === one.name) ?? one));
      return (now = [...now, ...edits.filter((edit) => edit.was === null).map(plain)]);
    },
    item_name_separators: () => separators,
    set_item_name_separators: ({ separators: list }) => {
      if (list.some((text) => text.trim() === "")) throw "Not saved: a separator cannot be empty or only spaces.";
      return (separators = list);
    },
    ...commands,
  });
  render(ShopsScreen, { onSaved: () => (seen.followed += 1) });
  await waitFor(() => assert.ok(document.querySelector("form")));
  return seen;
}

const button = (name, at = 0) => screen.getAllByRole("button", { name })[at];
const press = (name, at = 0) => fireEvent.click(button(name, at));
const names = () => screen.queryAllByRole("textbox", { name: t.accountName });
const row = (at) => document.querySelectorAll(".row")[at];
const shops = (at) => within(row(at)).getAllByRole("textbox", { name: t.shopName });
const type = (box, value) => fireEvent.input(box, { target: { value } });
const sent = (calls, command) => calls.filter((call) => call.command === command).map((call) => call.args);
const shown = () => names().map((box, at) => [box.value, ...shops(at).map((shop) => shop.value)]);
const under = (at) => [...row(at).querySelectorAll("p")].map((line) => line.textContent);

test("one Save writes every change: a rename, a shop moved, a new account; blanks are left out", async () => {
  const seen = await draw();
  assert.deepEqual(shown(), [["Toko Alfa", ...alfa.shops], ["Toko Beta", "Toko Beta"]]);
  assert.ok(button(SAVE).disabled, "nothing changed");
  await type(names()[0], "Toko Alfa Jaya");
  assert.deepEqual(under(0), [t.renamed]);
  await fireEvent.click(within(row(0)).getAllByRole("button", { name: t.removeShop })[1]);
  await fireEvent.click(within(row(1)).getByRole("button", { name: t.addShop }));
  await waitFor(() => assert.equal(document.activeElement, shops(1)[1], "ready to type"));
  await type(shops(1)[1], " Toko Alfa Official ");
  await press(t.addShop, 1);
  await press(t.newAccount);
  await waitFor(() => assert.equal(document.activeElement, names()[2]));
  assert.deepEqual(under(2), [], "nothing is wrong with one nothing is typed in");
  await press(SAVE);
  await waitFor(() => assert.equal(seen.followed, 1));
  assert.deepEqual(sent(seen.calls, "accounts_save"), [
    {
      edits: [
        { was: "Toko Alfa", name: "Toko Alfa Jaya", shops: ["Toko Alfa"] },
        { was: "Toko Beta", name: "Toko Beta", shops: ["Toko Beta", "Toko Alfa Official"] },
      ],
      deleted: [],
    },
  ]);
  assert.equal(asked.length, 0);
  assert.deepEqual(shown(), [["Toko Alfa Jaya", "Toko Alfa"], ["Toko Beta", "Toko Beta", "Toko Alfa Official"]]);
  assert.equal(screen.queryByText(foot.unsaved), null);
});

test("a wrong box says why under it and keeps Save off; Reset puts the file's accounts back", async () => {
  await draw();
  await press(t.newAccount);
  await type(shops(2)[0], "toko  beta");
  assert.deepEqual(under(2), [t.noName, t.other("Toko Beta")]);
  assert.ok(button(SAVE).disabled);
  assert.equal(button(SAVE).title, foot.notReady);
  await type(names()[2], "TOKO ALFA");
  assert.deepEqual(under(2), [t.nameTaken, t.other("Toko Beta")]);
  await type(shops(0)[1], "TokoAlfa");
  assert.deepEqual(under(0), [t.twice]);
  await press(foot.reset);
  assert.deepEqual(shown(), [["Toko Alfa", ...alfa.shops], ["Toko Beta", "Toko Beta"]]);
});

test("a delete is asked and done at Save, with the other changes", async () => {
  const seen = await draw();
  await press(t.deleteOne("Toko Beta"));
  assert.equal(names().length, 1);
  assert.equal(asked.length, 0);
  yes = false;
  await press(SAVE);
  assert.deepEqual(asked, [t.askDelete(["Toko Beta"])]);
  assert.equal(sent(seen.calls, "accounts_save").length, 0, "Cancel writes nothing");
  assert.equal(names().length, 1, "and leaves the page as typed");
  await press(t.deleteOne("Toko Alfa"));
  assert.equal(screen.queryByText(t.none), null, "none is written yet");
  yes = true;
  await press(SAVE);
  await screen.findByText(t.none);
  assert.deepEqual(asked[1], t.askDelete(["Toko Alfa", "Toko Beta"]));
  assert.deepEqual(sent(seen.calls, "accounts_save"), [{ edits: [], deleted: ["Toko Alfa", "Toko Beta"] }]);
});

test("a refused Save says why and keeps what was typed; an account's last box stays, empty", async () => {
  const why = "Toko & Co: an account is 1 to 40 letters.";
  const seen = await draw([beta], { accounts_save: () => Promise.reject(why) });
  await type(names()[0], "Toko & Co");
  await press(t.removeShop);
  assert.deepEqual(shown(), [["Toko & Co", ""]]);
  assert.ok(button(t.removeShop).disabled);
  await press(SAVE);
  await screen.findByText(why);
  assert.deepEqual(shown(), [["Toko & Co", ""]]);
  assert.equal(seen.followed, 0);
});

test("Item names: the separators with their spaces, written whole, the names behind the page following", async () => {
  const seen = await draw();
  await fireEvent.click(screen.getByRole("tab", { name: t.itemNames }));
  screen.getByText(t.itemNamesHint);
  const boxes = () => screen.queryAllByRole("textbox", { name: t.separator });
  assert.deepEqual(boxes().map((box) => box.value), [" | "]);
  await press(foot.addEntry);
  assert.ok(button(SAVE).disabled, "an empty box is left out");
  await type(boxes()[1], "  ");
  await press(SAVE);
  await screen.findByText(/only spaces/);
  assert.equal(seen.followed, 0);
  await type(boxes()[1], " / ");
  await press(SAVE);
  await waitFor(() => assert.equal(seen.followed, 1));
  assert.deepEqual(sent(seen.calls, "set_item_name_separators").at(-1), { separators: [" | ", " / "] });
  assert.equal(screen.queryByText(foot.unsaved), null, "drawn as written");
  await press(foot.remove);
  await press(foot.remove);
  await press(SAVE);
  await screen.findByText(t.noSeparators);
  assert.deepEqual(sent(seen.calls, "set_item_name_separators").at(-1), { separators: [] });
});

test("a tab left with unsaved changes asks first", async () => {
  await draw();
  const tab = (name) => fireEvent.click(screen.getByRole("tab", { name }));
  await tab(t.itemNames);
  await tab(t.accounts);
  assert.equal(asked.length, 0, "nothing typed, nothing asked");
  await type(names()[0], "Toko Gamma");
  yes = false;
  await tab(t.itemNames);
  assert.deepEqual(asked, [foot.askDiscard]);
  assert.equal(names()[0].value, "Toko Gamma", "kept when not discarded");
  yes = true;
  await tab(t.itemNames);
  await screen.findByText(t.itemNamesHint);
  await tab(t.accounts);
  assert.equal(names()[0].value, "Toko Alfa");
});

test("read-only, both tabs show what is written and every box and button is off", async () => {
  access.readOnly = true;
  await draw();
  for (const name of [t.accounts, t.itemNames]) {
    await fireEvent.click(screen.getByRole("tab", { name }));
    for (const one of [...screen.getAllByRole("textbox"), ...screen.getAllByRole("button")]) {
      assert.ok(one.matches(":disabled"), `${name}: ${one.textContent}`);
    }
  }
});

test("a file that does not read says why", async () => {
  useBackend({ accounts_list: () => Promise.reject("config.toml, line 2: it is broken"), item_name_separators: () => [] });
  render(ShopsScreen, { onSaved: () => {} });
  await screen.findByText("config.toml, line 2: it is broken");
  assert.equal(document.querySelector("form"), null);
});
