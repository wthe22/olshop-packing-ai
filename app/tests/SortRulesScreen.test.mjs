// @vitest-environment jsdom
// The Sort rules screen drawn and pressed: the open batch's rule with its label groups, an edit
// marked unsaved and saved, the rule's label order and a group's own, a group deleted after its
// question, leaving unsaved changes asked first, *Edit file as text* with its check, and what
// read-only takes away. The back end and the app's dialog are faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { afterEach, test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";
import { answerQuestions } from "./answers.mjs";

const { default: SortRulesScreen } = await import("../src/lib/SortRulesScreen.svelte");
const { texts } = await import("../src/texts.ts");
const { startTexts } = await import("../src/startTexts.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { mayClose } = await import("../src/lib/leaving.ts");

const words = texts.sortRules;

afterEach(() => {
  access.readOnly = false;
});

const tree = {
  root: {
    kind: "all",
    not: false,
    items: null,
    children: [{ Row: { not: false, field: "tracking_id", operator: "==", value: { text: "JY" } } }],
  },
};

// A file of two rules; the evening rule's groups are an SN group and the rest.
function backend(extra = {}) {
  return useBackend({
    rules_list: () => ({
      rules: [
        { name: "Default", enabled: true },
        { name: "Evening", enabled: true },
      ],
      text: '[[rule]]\nname = "Default"\n',
      couriers: [{ code: "SN", name: "Courier SN" }],
      draft_rule: "Evening",
    }),
    sort_rules: () => ({ rules: ["Default", "Evening"], preselected: "Default", last_used: "Default" }),
    rules_load: () => ({
      label_order: [
        { field: "content_orders", direction: "descending" },
        { field: "order_content", direction: "ascending" },
      ],
      groups: [
        { code: "SN", name: "Same day", filter: 'tracking_id == "JY"', label_order: null, origin: 0 },
        { code: "R", name: "Rest", filter: null, label_order: null, origin: 1 },
      ],
    }),
    accounts_list: () => [{ name: "Toko Alfa", shops: ["Toko Alfa"] }],
    filter_to_tree: () => tree,
    tree_to_filter: () => 'tracking_id == "JY"',
    rules_check: ({ card }) => ({
      errors: card.groups.map(() => null),
      general: null,
      counts: card.groups.map(() => 5),
    }),
    ...extra,
  });
}

function draw(props = {}) {
  const pressed = [];
  render(SortRulesScreen, {
    draftBatch: 3,
    onClose: () => pressed.push("close"),
    onSaved: () => pressed.push("saved"),
    ...props,
  });
  return pressed;
}

const button = (name) => screen.getByRole("button", { name });
const codes = () => screen.getAllByRole("textbox", { name: words.code }).map((box) => box.value);

test("opens on the open batch's rule, its groups in order with the count each takes", async () => {
  const calls = backend();
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  assert.deepEqual(calls.find((call) => call.command === "rules_load").args, { rule: "Evening" });
  assert.ok(screen.getByText(words.inBatchHead(3)));
  assert.equal(screen.getByRole("tab", { selected: true }).textContent.includes("Evening"), true);
  assert.equal(button(words.save).disabled, true);
  assert.equal(button(words.save).title, texts.parseRules.nothingChanged);
});

test("before the rules are loaded nothing is unsaved, so closing asks nothing", async () => {
  backend({ rules_load: () => new Promise(() => {}) });
  const asked = answerQuestions(() => true);
  draw();
  assert.equal(await mayClose(), true);
  assert.deepEqual(asked, []);
  assert.equal(screen.queryByText(words.unsaved), null);
});

test("a changed name is marked unsaved, and Save writes the groups and tells the shell", async () => {
  const calls = backend({ rules_save: () => undefined });
  const pressed = draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const name = screen.getAllByRole("textbox", { name: words.name })[0];
  await fireEvent.input(name, { target: { value: "Same day, early" } });
  await waitFor(() => assert.ok(screen.getByText(words.unsaved)));
  await fireEvent.click(button(words.save));
  await waitFor(() => assert.deepEqual(pressed, ["saved"]));
  const written = calls.find((call) => call.command === "rules_save").args;
  assert.equal(written.rule, "Evening");
  assert.deepEqual(
    written.card.groups.map((group) => group.name),
    ["Same day, early", "Rest"],
  );
});

test("the rule's label order chains its keys, and a group's own order is saved with it", async () => {
  const calls = backend({ rules_save: () => undefined });
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const order = texts.labelOrder;
  const legacyWords = "Orders of the same content High to low, then by Order content A to Z";
  assert.equal(screen.getAllByText(order.asRule(legacyWords)).length, 2);
  const fields = () => screen.getAllByRole("combobox", { name: order.field });
  await fireEvent.change(fields()[0], { target: { value: "total_quantity" } });
  await fireEvent.change(fields()[1], { target: { value: "name" } });
  await waitFor(() => assert.ok(screen.getByText(words.unsaved)));
  await fireEvent.click(button(order.addKey));
  assert.equal(fields().length, 3);
  await fireEvent.click(screen.getAllByRole("button", { name: order.removeKey })[2]);
  assert.equal(fields().length, 2);
  await fireEvent.click(screen.getAllByRole("checkbox", { name: order.ownOrder })[0]);
  // The group's own order starts as the rule's: its first key low to high, then moved down.
  const own = within(document.querySelector(".own-order"));
  await fireEvent.click(own.getByRole("radio", { name: "Low to high" }));
  await fireEvent.click(own.getAllByRole("button", { name: order.moveDown })[0]);
  await fireEvent.click(button(words.save));
  await waitFor(() => assert.ok(calls.some((call) => call.command === "rules_save")));
  const { card } = calls.find((call) => call.command === "rules_save").args;
  assert.deepEqual(card.label_order, [
    { field: "total_quantity", direction: "descending" },
    { field: "name", direction: "ascending" },
  ]);
  assert.deepEqual(card.groups[0].label_order, [
    { field: "name", direction: "ascending" },
    { field: "total_quantity", direction: "ascending" },
  ]);
  assert.equal(card.groups[1].label_order, null);
});

test("the last key removed leaves the read order, saved as no key; Sort by adds one back", async () => {
  const calls = backend({ rules_save: () => undefined });
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const order = texts.labelOrder;
  for (const at of [1, 0]) {
    await fireEvent.click(screen.getAllByRole("button", { name: order.removeKey })[at]);
  }
  assert.ok(screen.getByText(order.readLine));
  assert.equal(screen.getAllByText(order.asRule(order.read)).length, 2);
  await fireEvent.click(button(order.addFirst));
  assert.equal(screen.getAllByRole("combobox", { name: order.field }).length, 1);
  await fireEvent.click(screen.getAllByRole("button", { name: order.removeKey })[0]);
  await fireEvent.click(button(words.save));
  await waitFor(() => assert.ok(calls.some((call) => call.command === "rules_save")));
  const { card } = calls.find((call) => call.command === "rules_save").args;
  assert.deepEqual(card.label_order, []);
});

test("a group is deleted only when its question is answered yes", async () => {
  backend();
  let yes = false;
  const asked = answerQuestions(() => yes);
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  await fireEvent.click(screen.getAllByTitle(words.delete)[0]);
  await waitFor(() => assert.equal(asked.length, 1));
  assert.deepEqual(asked[0], words.askDelete("SN", "Same day"));
  assert.deepEqual(codes(), ["SN", "R"]);
  yes = true;
  await fireEvent.click(screen.getAllByTitle(words.delete)[0]);
  await waitFor(() => assert.deepEqual(codes(), ["R"]));
});

test("item conditions say which items, and offer an item's fields alone", async () => {
  const calls = backend();
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const box = () => document.querySelector(".boxes .group");
  const lists = (part) => [...part.querySelectorAll("select")].map((list) => [...list.options].map((option) => option.textContent));
  await fireEvent.click(button(words.addItemsBox));
  const ofItem = ["Product name", "Display name", "Variant", "Seller SKU", "Item quantity"];
  const whichItems = [words.everyItem, words.anyItem, words.noItem, words.notEveryItem];
  const head = () => box().querySelector(".head");
  assert.deepEqual(lists(head()), [whichItems], "one condition is joined with nothing");
  assert.deepEqual(lists(box().querySelector(".row"))[0], ofItem);
  await fireEvent.change(box().querySelector("select"), { target: { value: "not any" } });
  await fireEvent.click(within(box()).getByRole("button", { name: words.addBox }));
  assert.deepEqual(lists(head()), [whichItems, [words.matchesAll, words.matchesAny]], "two are");
  const inner = () => box().querySelector(".group");
  assert.deepEqual(lists(inner().querySelector(".row"))[0], ofItem, "a box in it too");
  assert.equal(screen.getAllByRole("button", { name: words.addItemsBox }).length, 1, "none inside it");
  const sent = calls.findLast((call) => call.command === "tree_to_filter").args.tree.root.children[1].Group;
  const row = { Row: { not: false, field: "name", operator: "contains", value: { text: "" } } };
  assert.deepEqual(sent, {
    kind: "all",
    not: true,
    items: "any",
    children: [row, { Group: { kind: "all", not: false, items: null, children: [row] } }],
  });
  await fireEvent.click(within(inner()).getAllByTitle(words.remove)[1]);
  assert.equal(inner(), null, "a box goes with its last condition");
  await fireEvent.click(within(head()).getByTitle(words.remove));
  assert.equal(box(), null);
});

test("a condition and a box are turned around in their own lists", async () => {
  const calls = backend();
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const root = () => calls.findLast((call) => call.command === "tree_to_filter").args.tree.root;
  const change = (part, value) => fireEvent.change(document.querySelector(part), { target: { value } });
  await change(".boxes > .row .second", "not starts_with");
  assert.deepEqual([root().children[0].Row.not, root().children[0].Row.operator], [true, "starts_with"]);
  await change(".boxes > .row .first", "total_quantity");
  assert.deepEqual([root().children[0].Row.not, root().children[0].Row.operator], [false, "=="]);
  await change(".boxes > .head select", "not any");
  assert.deepEqual([root().not, root().kind], [true, "any"]);
});

test("what is added to a box gets the cursor in its value", async () => {
  backend();
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const boxes = document.querySelector(".boxes");
  const typedIn = (part) => assert.equal(document.activeElement, [...part.querySelectorAll(".value")].at(-1));
  await fireEvent.click(within(boxes).getByRole("button", { name: words.addCondition }));
  await waitFor(() => typedIn(boxes));
  await fireEvent.click(within(boxes).getByRole("button", { name: words.addItemsBox }));
  await waitFor(() => typedIn(boxes.querySelector(".group")));
});

test("Account equals picks from the accounts, one that is gone among them while the filter names it", async () => {
  backend({
    filter_to_tree: () => ({
      root: {
        kind: "all",
        not: false,
        items: null,
        children: [{ Row: { not: false, field: "account", operator: "==", value: { text: "Toko Lama" } } }],
      },
    }),
  });
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const picks = document.querySelector(".boxes select.value");
  assert.equal(picks.value, "Toko Lama");
  assert.deepEqual([...picks.options].map((option) => option.textContent), ["Toko Lama", "Toko Alfa", "No account"]);
});

test("another rule's tab with unsaved changes asks first; a no stays on the rule", async () => {
  const calls = backend();
  const asked = answerQuestions(() => false);
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  await fireEvent.input(screen.getAllByRole("textbox", { name: words.name })[0], { target: { value: "Changed" } });
  await waitFor(() => assert.ok(screen.getByText(words.unsaved)));
  await fireEvent.click(screen.getByRole("tab", { name: /Default/ }));
  await waitFor(() => assert.deepEqual(asked, [texts.askUnsaved(words.theRule("Evening"), true)]));
  assert.equal(calls.filter((call) => call.command === "rules_load").length, 1);
});

test("Add group puts a new group above the rest, an unsaved change", async () => {
  backend();
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  await fireEvent.click(button(words.addGroup));
  await waitFor(() => assert.deepEqual(codes(), ["SN", "X", "R"]));
  assert.ok(screen.getByText(words.unsaved));
});

test("what is greyed says why: a group beside the rest, Boxes over a mistake, the only rule's switch", async () => {
  backend({
    rules_list: () => ({ rules: [{ name: "Evening", enabled: true }], text: "", couriers: [], draft_rule: null }),
    rules_check: ({ card }) => ({
      errors: card.groups.map((group) => (group.filter === "name" ? "line 1, column 5: a mistake" : null)),
      general: null,
      counts: null,
    }),
  });
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  assert.equal(screen.getByRole("switch").title, words.keptLast);
  assert.equal(screen.getAllByRole("button", { name: words.deleteRule })[0].title, words.keptLast);
  const tools = (name) => screen.getAllByRole("button", { name }).slice(-2);
  assert.deepEqual(tools(words.moveUp).map((tool) => tool.title), [words.moveUp, words.restStaysLast]);
  assert.deepEqual(tools(words.moveDown).map((tool) => tool.title), [words.restStaysLast, words.moveDown]);
  assert.ok([...tools(words.moveUp), ...tools(words.moveDown)].every((tool) => tool.disabled));

  await fireEvent.click(button(words.textMode));
  await fireEvent.input(document.querySelector(".filter-text"), { target: { value: "name" } });
  await waitFor(() => assert.equal(button(words.boxes).disabled, true));
  assert.equal(button(words.boxes).title, words.fixMistake);
  assert.equal(button(words.save).title, words.fixMistake);
});

test("Edit file as text shows the file, and a text the check refuses keeps Save off", async () => {
  backend({
    rules_check_text: () => {
      throw new Error("line 1: unknown key colour");
    },
  });
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  await fireEvent.click(button(words.editFile));
  const text = screen.getByRole("textbox");
  assert.match(text.value, /name = "Default"/);
  await fireEvent.input(text, { target: { value: "colour = 1" } });
  await waitFor(() => assert.ok(screen.getByText(/unknown key colour/)));
  assert.equal(button(words.save).disabled, true);
  assert.equal(button(words.save).title, words.fixMistake);
  answerQuestions(() => "other");
  await fireEvent.click(button(words.cancel));
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
});

test("Save in the question writes the changes and lets the page close; refused, the page stays and says why", async () => {
  let refuse = true;
  const calls = backend({
    rules_save: () => {
      if (refuse) throw new Error("the file is open in Excel");
    },
  });
  answerQuestions(() => true);
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const name = () => screen.getAllByRole("textbox", { name: words.name })[0];
  await fireEvent.input(name(), { target: { value: "Changed" } });
  assert.equal(await mayClose(), false);
  await waitFor(() => assert.ok(screen.getByText(/open in Excel/)));
  assert.equal(name().value, "Changed");
  refuse = false;
  assert.equal(await mayClose(), true);
  assert.equal(calls.findLast((call) => call.command === "rules_save").args.card.groups[0].name, "Changed");
});

test("text typed into the file is asked about before it is left, by Cancel, another rule or closing", async () => {
  backend({ rules_check_text: () => undefined });
  let answer = false;
  const asked = answerQuestions(() => (answer ? "other" : "cancel"));
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  await fireEvent.click(button(words.editFile));
  await waitFor(() => assert.ok(screen.getByRole("textbox", { name: words.fileText })));
  assert.equal(button(words.save).disabled, true, "nothing to save yet");
  await fireEvent.input(screen.getByRole("textbox"), { target: { value: "# mine" } });
  await fireEvent.click(button(words.cancel));
  await fireEvent.click(screen.getByRole("tab", { name: /Default/ }));
  assert.equal(await mayClose(), false);
  assert.deepEqual(asked, Array(3).fill(texts.askUnsaved(words.theFile, true)));
  assert.equal(screen.getByRole("textbox").value, "# mine", "a no keeps the text");
  answer = true;
  await fireEvent.click(button(words.cancel));
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  await fireEvent.click(button(words.editFile));
  await waitFor(() => assert.match(screen.getByRole("textbox").value, /name = "Default"/));
});

test("unsaved groups are asked about before the file is edited as text", async () => {
  backend();
  let answer = false;
  const asked = answerQuestions(() => (answer ? "other" : "cancel"));
  draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const name = () => screen.getAllByRole("textbox", { name: words.name })[0];
  await fireEvent.input(name(), { target: { value: "Changed" } });
  await fireEvent.click(button(words.editFile));
  await waitFor(() => assert.deepEqual(asked, [texts.askUnsaved(words.theRule("Evening"), true)]));
  assert.equal(name().value, "Changed");
  answer = true;
  await fireEvent.click(button(words.editFile));
  await waitFor(() => assert.ok(screen.getByRole("textbox", { name: words.fileText })));
  await fireEvent.click(button(words.cancel));
  await waitFor(() => assert.equal(name().value, "Same day", "the groups are the file's again"));
});

test("Cancel asks as the screen's × does when the rule was changed, and closes at once when it was not", async () => {
  backend();
  let answer = "cancel";
  const asked = answerQuestions(() => answer);
  const pressed = draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  const name = () => screen.getAllByRole("textbox", { name: words.name })[0];
  await fireEvent.input(name(), { target: { value: "Changed" } });
  await fireEvent.click(button(words.cancel));
  await waitFor(() => assert.deepEqual(asked, [texts.askUnsaved(words.theRule("Evening"), true)]));
  assert.deepEqual([pressed, name().value], [[], "Changed"], "Cancel in the question keeps the screen");
  answer = "other";
  await fireEvent.click(button(words.cancel));
  await waitFor(() => assert.deepEqual(pressed, ["close"]));

  cleanup();
  const unchanged = draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  await fireEvent.click(button(words.cancel));
  await waitFor(() => assert.deepEqual(unchanged, ["close"]));
  assert.equal(asked.length, 2, "nothing changed, nothing asked");
});

test("read-only: no Save, no Add group and no Edit file as text; Cancel closes", async () => {
  access.readOnly = true;
  backend();
  const pressed = draw();
  await waitFor(() => assert.deepEqual(codes(), ["SN", "R"]));
  assert.equal(screen.queryByRole("button", { name: words.save }), null);
  assert.equal(screen.queryByRole("button", { name: words.addGroup }), null);
  assert.equal(screen.queryByRole("button", { name: words.editFile }), null);
  assert.equal(screen.getByRole("switch").title, startTexts.dayLine);
  await fireEvent.click(button(words.cancel));
  assert.deepEqual(pressed, ["close"]);
});

test("a file that does not load names why", async () => {
  backend({
    rules_list: () => {
      throw new Error("config.toml cannot be read");
    },
  });
  draw();
  await waitFor(() => assert.ok(screen.getByText(/config.toml cannot be read/)));
});

test("typing checks the groups once, when it rests; the file's text too", async () => {
  const calls = backend({ rules_check_text: () => undefined });
  const checks = (command) => calls.filter((call) => call.command === command);
  draw();
  await waitFor(() => assert.equal(checks("rules_check").length, 1));
  const name = screen.getAllByRole("textbox", { name: words.name })[0];
  for (const value of ["S", "Sa", "Sam"]) await fireEvent.input(name, { target: { value } });
  assert.equal(checks("rules_check").length, 1, "none at a letter");
  await waitFor(() => assert.equal(checks("rules_check").length, 2));
  assert.equal(checks("rules_check")[1].args.card.groups[0].name, "Sam");

  answerQuestions(() => "other");
  await fireEvent.click(button(words.editFile));
  const text = await screen.findByRole("textbox", { name: words.fileText });
  for (const value of ["#", "# m", "# mine"]) await fireEvent.input(text, { target: { value } });
  await waitFor(() => assert.equal(checks("rules_check_text").length, 1));
  assert.equal(checks("rules_check_text")[0].args.text, "# mine");
});
