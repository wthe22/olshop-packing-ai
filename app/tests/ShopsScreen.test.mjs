// @vitest-environment jsdom
// The Shops page drawn and pressed: the accounts viewed as a table with no button, **Edit** with one
// account's form beside the list of them, a Save that writes that account alone, a rename, a new account,
// what stands under a wrong box, **Delete** asked first, unsaved changes asked about before leaving, the
// separators with their spaces, and read-only. The back end is faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { afterEach, beforeEach, test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

import { answerQuestions } from "./answers.mjs";
import { useBackend } from "./backend.mjs";

const { default: ShopsScreen } = await import("../src/lib/ShopsScreen.svelte");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { startTexts } = await import("../src/startTexts.ts");
const { texts } = await import("../src/texts.ts");

// jsdom measures nothing: the bar of tabs, kept at the top, is 0 pixels tall here.
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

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
  await waitFor(() => assert.ok(screen.getByRole("tab", { name: t.accounts })));
  await waitFor(() => assert.ok(document.querySelector("table, .none")));
  return seen;
}

const button = (name, at = 0) => screen.getAllByRole("button", { name })[at];
const press = (name, at = 0) => fireEvent.click(button(name, at));
const mode = (name) => fireEvent.click(screen.getByRole("radio", { name }));
const list = () => screen.getByRole("navigation", { name: t.accounts });
const listed = () => within(list()).queryAllByRole("button").map((line) => line.textContent.trim());
const nameBox = () => screen.getByRole("textbox", { name: t.accountName });
const shops = () => screen.queryAllByRole("textbox", { name: t.shopName });
const title = () => document.querySelector("h3")?.textContent;
const type = (box, value) => fireEvent.input(box, { target: { value } });
const sent = (calls, command) => calls.filter((call) => call.command === command).map((call) => call.args);
const rows = () => [...document.querySelectorAll("tbody tr")].map((row) => [...row.cells].map((cell) => cell.textContent));
const wrong = () => [...document.querySelectorAll(".fields .wrong")].map((line) => line.textContent);

test("viewed, the accounts are a table with their shops and no button; Edit opens the first", async () => {
  await draw([alfa, beta, { name: "Toko Gamma", shops: [] }]);
  screen.getByText(t.shopHint);
  assert.deepEqual(rows(), [
    ["Toko Alfa", "Toko AlfaToko Alfa Official"],
    ["Toko Beta", "Toko Beta"],
    ["Toko Gamma", foot.none],
  ]);
  assert.deepEqual([...document.querySelectorAll(".chip")].map((chip) => chip.textContent).slice(0, 2), alfa.shops);
  assert.equal(screen.queryAllByRole("textbox").length, 0, "the text is free to select and copy");
  assert.equal(screen.queryByRole("button", { name: t.newOne }), null, "adding is in Edit");
  await mode(foot.edit);
  assert.equal(title(), "Toko Alfa");
  assert.equal(nameBox().value, "Toko Alfa");
  assert.deepEqual(shops().map((box) => box.value), alfa.shops);
  assert.deepEqual(listed(), ["Toko Alfa", "Toko Beta", "Toko Gamma", t.newOne]);
  await mode(foot.view);
  assert.equal(rows().length, 3);
});

test("Save writes the account open alone, a rename said under its name, and the form stays on it", async () => {
  const seen = await draw();
  await mode(foot.edit);
  assert.ok(button(SAVE).disabled, "nothing changed");
  await type(nameBox(), "Toko Alfa Jaya");
  screen.getByText(t.renamed);
  await fireEvent.click(screen.getAllByRole("button", { name: t.removeShop })[1]);
  await press(t.addShop);
  await waitFor(() => assert.equal(document.activeElement, shops()[1], "ready to type"));
  await type(shops()[1], " 6280000000001 ");
  await press(t.addShop);
  await press(SAVE);
  await waitFor(() => assert.equal(seen.followed, 1));
  assert.deepEqual(sent(seen.calls, "accounts_save"), [
    { edits: [{ was: "Toko Alfa", name: "Toko Alfa Jaya", shops: ["Toko Alfa", "6280000000001"] }], deleted: [] },
  ]);
  assert.equal(title(), "Toko Alfa Jaya");
  assert.deepEqual(shops().map((box) => box.value), ["Toko Alfa", "6280000000001"]);
  assert.deepEqual(listed(), ["Toko Alfa Jaya", "Toko Beta", t.newOne]);
  assert.equal(screen.queryByText(foot.unsaved), null);
});

test("a new account: its form open in the list, the cursor in its name, then written and opened", async () => {
  const seen = await draw();
  await mode(foot.edit);
  await press(t.newOne);
  assert.equal(title(), t.newOne);
  await waitFor(() => assert.equal(document.activeElement, nameBox()));
  assert.equal(screen.queryByRole("button", { name: t.delete }), null, "nothing to delete yet");
  assert.ok(button(SAVE).disabled, "nothing typed");
  await type(nameBox(), "Toko Gamma");
  await type(shops()[0], "Toko Gamma");
  await press(SAVE);
  await waitFor(() => assert.equal(seen.followed, 1));
  assert.deepEqual(sent(seen.calls, "accounts_save"), [
    { edits: [{ was: null, name: "Toko Gamma", shops: ["Toko Gamma"] }], deleted: [] },
  ]);
  assert.equal(title(), "Toko Gamma");
  assert.deepEqual(listed(), ["Toko Alfa", "Toko Beta", "Toko Gamma", t.newOne]);
});

test("a wrong box says why under it and in the foot, and keeps Save off; Reset puts the account back", async () => {
  await draw();
  await mode(foot.edit);
  await type(nameBox(), "TOKO BETA");
  await type(shops()[1], "toko  beta");
  assert.deepEqual(wrong(), [t.nameTaken, t.other("Toko Beta")]);
  assert.ok(button(SAVE).disabled);
  assert.equal(button(SAVE).title, foot.notReady);
  await type(nameBox(), "");
  await type(shops()[1], "TokoAlfa");
  assert.deepEqual(wrong(), [t.noName, t.twice]);
  await press(foot.reset);
  assert.equal(nameBox().value, "Toko Alfa");
  assert.deepEqual(shops().map((box) => box.value), alfa.shops);
  assert.deepEqual(wrong(), []);
});

test("Delete is asked first; Cancel writes nothing, Delete opens the first account left, then a new one", async () => {
  const seen = await draw();
  await mode(foot.edit);
  yes = false;
  await press(t.delete);
  assert.deepEqual(asked, [t.askDelete("Toko Alfa")]);
  assert.equal(sent(seen.calls, "accounts_save").length, 0, "Cancel writes nothing");
  yes = true;
  await press(t.delete);
  await waitFor(() => assert.equal(title(), "Toko Beta"));
  await press(t.delete);
  await waitFor(() => assert.equal(title(), t.newOne));
  assert.deepEqual(sent(seen.calls, "accounts_save"), [
    { edits: [], deleted: ["Toko Alfa"] },
    { edits: [], deleted: ["Toko Beta"] },
  ]);
  await mode(foot.view);
  screen.getByText(t.none);
});

test("a refused Save says why and keeps what was typed; an account's last box stays, empty", async () => {
  const why = "Not saved: an account name must be 1 to 40 letters.";
  const seen = await draw([beta], { accounts_save: () => Promise.reject(why) });
  await mode(foot.edit);
  await type(nameBox(), "Toko & Co");
  await press(t.removeShop);
  assert.deepEqual(shops().map((box) => box.value), [""]);
  assert.deepEqual([button(t.removeShop).disabled, button(t.removeShop).title], [true, t.nothingToRemove]);
  await press(SAVE);
  await screen.findByText(why);
  assert.equal(nameBox().value, "Toko & Co");
  assert.equal(seen.followed, 0);
});

test("another account, View, or another tab, left with unsaved changes asks first", async () => {
  const seen = await draw();
  await mode(foot.edit);
  await fireEvent.click(within(list()).getByRole("button", { name: "Toko Beta" }));
  assert.equal(asked.length, 0, "nothing typed, nothing asked");
  await type(nameBox(), "Toko Gamma");
  yes = false;
  await fireEvent.click(within(list()).getByRole("button", { name: "Toko Alfa" }));
  await mode(foot.view);
  await fireEvent.click(screen.getByRole("tab", { name: t.itemNames }));
  assert.deepEqual(asked, Array(3).fill(texts.askUnsaved(null, true)));
  assert.equal(nameBox().value, "Toko Gamma", "kept on Cancel");
  yes = "other";
  await fireEvent.click(within(list()).getByRole("button", { name: "Toko Alfa" }));
  await waitFor(() => assert.equal(title(), "Toko Alfa"));
  assert.equal(nameBox().value, "Toko Alfa");
  assert.deepEqual(sent(seen.calls, "accounts_save"), [], "discarded");

  await type(nameBox(), "Toko Delta");
  yes = true;
  await fireEvent.click(within(list()).getByRole("button", { name: "Toko Beta" }));
  await waitFor(() => assert.equal(title(), "Toko Beta"));
  assert.deepEqual(listed(), ["Toko Delta", "Toko Beta", t.newOne], "saved, then left");

  await type(nameBox(), "Toko Delta");
  yes = false;
  await mode(foot.view);
  assert.deepEqual(asked.at(-1), texts.askUnsaved(null, false), "a name taken cannot be saved");
});

test("Item names: the separators with their spaces, written whole, the names behind the page following", async () => {
  const seen = await draw();
  await fireEvent.click(screen.getByRole("tab", { name: t.itemNames }));
  screen.getByText(t.itemNamesHint);
  assert.equal(screen.queryByRole("radio", { name: foot.edit }), null, "a form of its own");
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

test("read-only, the accounts are viewed, Edit is off, and Item names' boxes and buttons are off", async () => {
  access.readOnly = true;
  await draw();
  assert.equal(rows().length, 2);
  const edit = screen.getByRole("radio", { name: foot.edit });
  assert.deepEqual([edit.disabled, edit.title], [true, startTexts.dayLine]);
  await fireEvent.click(screen.getByRole("tab", { name: t.itemNames }));
  for (const name of [foot.remove, foot.addEntry, SAVE]) assert.equal(button(name).title, startTexts.dayLine, name);
  for (const one of [...screen.getAllByRole("textbox"), ...screen.getAllByRole("button")]) {
    assert.ok(one.matches(":disabled"), one.textContent);
  }
});

test("a file that does not read says why", async () => {
  useBackend({ accounts_list: () => Promise.reject("config.toml, line 2: it is broken"), item_name_separators: () => [] });
  render(ShopsScreen, { onSaved: () => {} });
  await screen.findByText("config.toml, line 2: it is broken");
  assert.equal(document.querySelector("form, table"), null);
});
