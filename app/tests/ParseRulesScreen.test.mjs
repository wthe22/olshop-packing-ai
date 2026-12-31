// @vitest-environment jsdom
// The Parse rules page's couriers and label profiles drawn and pressed. Viewed: the couriers' table
// with the profiles that name each, the profiles' table, each courier with its profiles under it, and
// no button: nothing opens, nothing is added. Edited (**Edit**): a form beside the list of them, the
// first opened, another in one press, **Save** keeping the form open, **View** and Esc going back,
// unsaved changes asked first; couriers A–Z, each with its ID; a courier's **+** in the list adding a
// profile, saved as it opens; **+ New courier** making one under its ID, drafted from its name, with no
// profile; **Delete** asked first and greyed while a sort rule picks it; a profile's switch on top,
// **Reset**, what the owner changed sent, logos by their hash, only while editing: one forgotten, one
// moved; profiles A–Z; the images that are not couriers counted under the table, edited from the end
// of the profiles' list. The lists' tabs and read-only mode are in ParseRulesLists.test.mjs. The back
// end is faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";
import {
  rule,
  profile,
  rules,
  backend,
  sent,
  tab,
  form,
  table,
  mode,
  list,
  line,
  addIn,
  heading,
  courierRow,
  group,
  profileRow,
  namesOf,
} from "./parseRulesKit.mjs";
import { answerQuestions } from "./answers.mjs";

const { default: ParseRulesScreen } = await import("../src/lib/ParseRulesScreen.svelte");
const { texts } = await import("../src/texts.ts");

const t = texts.parseRules;
const cw = texts.couriers;
const pw = texts.profiles;

test("couriers are viewed as a table, A–Z with their IDs; Edit opens the first beside the list of them; Save stays; New courier; Delete asks first", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByRole("tab", { name: t.couriers, selected: true });
  await screen.findByText("Kurir Kilat");
  assert.equal(screen.getByRole("radio", { name: t.view }).getAttribute("aria-checked"), "true", "viewed first");
  const chips = [...courierRow("Gojek").querySelectorAll(".chip")];
  assert.deepEqual(
    chips.map((chip) => [chip.textContent, chip.title]),
    [
      ["Default", ""],
      ["Old", t.disabled],
    ],
    "a box each profile, the disabled one marked",
  );
  assert.ok(within(courierRow("Kurir Kilat")).getByText(t.none));
  const names = [...document.querySelectorAll("td.name")].map((cell) => cell.textContent);
  assert.deepEqual(names, ["Gojek", "J&T Express", "Kurir Kilat"], "A–Z, whatever the file's order");
  assert.equal(courierRow("J&T Express").querySelector("td.id").textContent, "jnt", "its ID beside its name");
  assert.equal(within(table()).queryAllByRole("button").length, 0, "a row opens nothing: its text can be copied");
  assert.equal(screen.queryByRole("button", { name: t.newCourier }), null, "adding is in Edit");

  await mode(t.edit);
  assert.equal(screen.queryByRole("dialog"), null, "no dialog over the page");
  assert.equal(table(), null, "the form stands in place of the table");
  assert.ok(heading("Gojek"), "the first courier opens");
  assert.equal(line("Gojek", 0, list(t.couriers)).getAttribute("aria-current"), "true");
  assert.equal(within(form()).getAllByRole("textbox").length, 1, "a courier's form asks its name alone");
  assert.equal(form().querySelector("code").textContent, "gojek", "its ID shown, never changed");
  assert.equal(within(form()).getByRole("button", { name: cw.save }).disabled, true, "nothing changed yet");
  assert.equal(within(form()).queryByRole("button", { name: cw.cancel }), null, "View leaves it, no Cancel");

  await fireEvent.click(line("Kurir Kilat", 0, list(t.couriers)));
  await fireEvent.input(within(form()).getByRole("textbox"), { target: { value: "Kilat" } });
  assert.ok(within(form()).getByText(t.unsaved));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => heading("Kilat"));
  assert.deepEqual(sent(calls, "courier_rename"), [{ code: "kilat", name: "Kilat" }]);
  assert.equal(within(form()).getByRole("textbox").value, "Kilat", "Save keeps the form open on it");
  assert.equal(within(form()).queryByText(t.unsaved), null);
  await fireEvent.keyDown(window, { key: "Escape" });
  assert.ok(table(), "Esc views the table");

  await mode(t.edit);
  await fireEvent.click(within(list(t.couriers)).getByRole("button", { name: t.newCourier }));
  assert.ok(heading(t.newCourier));
  assert.equal(list(t.couriers).querySelector(".extra.chosen").textContent, t.newCourier, "the new one shows in the list");
  const boxes = within(form()).getAllByRole("textbox");
  assert.equal(boxes.length, 2, "its name and its ID, no tracking ID");
  const [name, id] = boxes;
  assert.equal(within(form()).queryByRole("button", { name: cw.delete }), null);
  await fireEvent.input(name, { target: { value: "Gojek Kilat" } });
  assert.equal(id.value, "gojek-kilat", "drafted from the name");
  await fireEvent.input(id, { target: { value: "gojek" } });
  assert.ok(within(form()).getByText(cw.codeTaken));
  assert.equal(within(form()).getByRole("button", { name: cw.save }).disabled, true, "another courier's ID");
  await fireEvent.input(id, { target: { value: "gk" } });
  await fireEvent.input(name, { target: { value: "JNE" } });
  assert.equal(id.value, "gk", "typed, the ID no longer follows the name");
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => heading("JNE"));
  assert.deepEqual(sent(calls, "courier_add"), [{ edit: { code: "gk", name: "JNE", tracking_id: null } }]);
  assert.ok(within(form()).getByRole("button", { name: cw.delete }), "it stays open, now written");
  assert.equal(form().querySelector("code").textContent, "gk");
  await mode(t.view);
  assert.ok(within(courierRow("JNE")).getByText(t.none), "a new courier comes with no label profile");

  await mode(t.edit);
  await fireEvent.click(line("Gojek", 0, list(t.couriers)));
  const remove = within(form()).getByRole("button", { name: cw.delete });
  assert.equal(remove.disabled, true, "a sort rule picks it");
  assert.equal(remove.title, cw.picked("harian"));

  await fireEvent.click(line("J&T Express", 0, list(t.couriers)));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.delete }));
  await waitFor(() => heading("Gojek"));
  assert.deepEqual(asked[0], cw.askDelete("J&T Express", "jnt", 1));
  await tab(t.profiles);
  assert.equal(within(list()).queryByText("J&T Express"), null, "its profiles go too");
});

test("the profiles' table: each courier over its profiles, a tracking ID as its words and its pattern, no button", async () => {
  backend();
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  assert.deepEqual(namesOf("J&T Express"), ["Default"]);
  assert.deepEqual(namesOf("Gojek"), ["Default", "Old"], "two couriers may each have a Default");
  assert.ok(within(group("Kurir Kilat")).getByText(t.noProfile));

  const gojek = profileRow("Gojek", "Default");
  const id = gojek.querySelector("td.ids div");
  assert.equal(id.querySelector(".caption").textContent, "Kode Pengambilan:");
  assert.equal(id.querySelector("code").textContent, "[A-Z]{2}\\d{4}");
  assert.equal(id.title, "pickup code", "the rule's description on hover");
  assert.equal(profileRow("J&T Express", "Default").querySelector("td.ids .caption"), null, "read anywhere");
  assert.deepEqual(
    [...gojek.querySelectorAll(".chip")].map((chip) => chip.textContent),
    ["GKS", "GKS"],
  );
  assert.equal(profileRow("J&T Express", "Default").querySelector("td.num").textContent, "1", "its logos counted");
  assert.ok(within(profileRow("Gojek", "Old")).getByText(t.disabled));
  assert.equal(within(gojek).queryByText(t.disabled), null);
  assert.equal(within(table()).queryAllByRole("button").length, 0, "a row opens nothing; adding is in Edit");
});

test("a courier's profiles are shown A–Z, case ignored, numbers in number order; the file keeps its order", async () => {
  const shuffled = ["Web", "default", "Bulk 10", "Bulk 9"].map((name) => profile(name, "jnt"));
  useBackend({ parse_rules: () => ({ ...rules(), profiles: shuffled }) });
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  const sorted = ["Bulk 9", "Bulk 10", "default", "Web"];
  const chips = () => [...courierRow("J&T Express").querySelectorAll(".chip")].map((chip) => chip.textContent);
  assert.deepEqual(chips(), sorted, "on the Couriers tab");
  await tab(t.profiles);
  assert.deepEqual(namesOf("J&T Express"), sorted, "in the table");
  await mode(t.edit);
  await waitFor(() => assert.ok(list()));
  assert.deepEqual(
    [...list().querySelectorAll("button.item")].map((button) => button.textContent),
    [...sorted, t.notCouriersItem],
    "beside the form, the images that are not couriers last",
  );
  assert.ok(heading(t.profileTitle("J&T Express", "Bulk 9")), "Edit opens the first");
});

test("a profile's form stands beside every profile, its switch on top; Reset; Save sends what was changed and stays", async () => {
  const calls = backend();
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  await mode(t.edit);
  assert.ok(heading(t.profileTitle("Gojek", "Default")), "the first profile opens, its courier first A–Z");

  await fireEvent.click(line("Default", 1));
  assert.ok(heading(t.profileTitle("J&T Express", "Default")));
  await fireEvent.click(line("Default", 0));
  assert.equal(screen.queryByRole("dialog"), null, "no dialog over the page");
  assert.equal(table(), null, "the form stands in place of the table");
  assert.ok(heading(t.profileTitle("Gojek", "Default")));
  const chosen = [...list().querySelectorAll("button.item")].filter((one) => one.getAttribute("aria-current"));
  assert.equal(chosen.length, 1);
  assert.equal(chosen[0], line("Default", 0), "the one open is Gojek's, not J&T Express's");

  const edit = form();
  const toggle = within(edit).getByRole("switch", { name: pw.enabled });
  assert.equal(toggle.getAttribute("aria-checked"), "true");
  assert.ok(within(edit).getByText(pw.enabledHint));
  assert.ok(
    toggle.compareDocumentPosition(within(edit).getByRole("textbox", { name: pw.name })) &
      Node.DOCUMENT_POSITION_FOLLOWING,
    "the switch stands before the fields",
  );
  assert.equal(within(edit).queryByRole("button", { name: cw.cancel }), null, "View leaves it, no Cancel");
  const name = within(edit).getByRole("textbox", { name: pw.name });
  assert.equal(name.value, "Default");
  const reset = within(edit).getByRole("button", { name: t.reset });
  assert.equal(reset.disabled, true, "nothing to reset yet");
  await fireEvent.input(name, { target: { value: "Gojek 2" } });
  await fireEvent.click(toggle);
  assert.ok(within(edit).getByText(t.unsaved));
  await fireEvent.click(reset);
  assert.equal(name.value, "Default", "Reset puts the name back");
  assert.equal(toggle.getAttribute("aria-checked"), "true", "and the switch");
  assert.equal(within(edit).queryByText(t.unsaved), null);
  assert.ok(form(), "the form stays");

  const [caption] = within(edit).getAllByRole("textbox", { name: t.textBefore });
  assert.equal(caption.value, "Kode Pengambilan");
  await fireEvent.click(within(edit).getAllByRole("button", { name: t.addEntry })[0]);
  const patterns = within(edit).getAllByRole("textbox", { name: t.pattern });
  await fireEvent.input(patterns[1], { target: { value: "GK\\d{8}" } });
  await fireEvent.click(within(edit).getAllByRole("button", { name: t.up })[1]);
  await fireEvent.input(within(edit).getAllByRole("textbox", { name: t.pattern })[1], {
    target: { value: "[A-Z]{2}\\d{4" },
  });
  assert.ok(within(edit).getByText(t.notRegex));
  assert.equal(within(edit).getByRole("button", { name: cw.save }).disabled, true);
  await fireEvent.input(within(edit).getAllByRole("textbox", { name: t.pattern })[1], {
    target: { value: "[A-Z]{2}\\d{4}" },
  });
  const example = within(edit).getByRole("textbox", { name: t.example });
  assert.ok(within(edit).getByText(t.exampleHint));
  await fireEvent.input(example, { target: { value: " AB1234 " } });
  assert.ok(within(edit).getByText(t.exampleFits(1)));
  const marked = () => within(edit).getAllByRole("textbox", { name: t.pattern }).map((box) => box.classList.contains("fits"));
  assert.deepEqual(marked(), [false, true], "the row whose pattern the ID fits is marked");
  await fireEvent.input(example, { target: { value: "AB12" } });
  assert.ok(within(edit).getByText(t.exampleFits(0)));
  assert.deepEqual(marked(), [false, false]);
  await fireEvent.click(toggle);
  assert.ok(within(edit).getByText(pw.disabled));
  assert.ok(within(edit).getByText(pw.disabledHint));

  await fireEvent.input(name, { target: { value: "Old" } });
  await fireEvent.click(within(edit).getByRole("button", { name: cw.save }));
  await within(edit).findByText('There is already a profile "Old".');
  await fireEvent.input(name, { target: { value: "App" } });
  await fireEvent.click(within(edit).getByRole("button", { name: cw.save }));
  await waitFor(() => heading(t.profileTitle("Gojek", "App")));
  assert.deepEqual(sent(calls, "profile_change")[1], {
    courier: "gojek",
    name: "Default",
    edit: {
      name: "App",
      courier_code: "gojek",
      enabled: false,
      logos: [],
      tracking_ids: [rule(null, "", "GK\\d{8}"), rule(0, "Kode Pengambilan", "[A-Z]{2}\\d{4}", "pickup code")],
      keywords: ["GKS", "GKS"],
    },
  });
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "App", "Save keeps the form open on it");
  assert.equal(line("App").getAttribute("aria-current"), "true");
  assert.equal(within(form()).queryByText(t.unsaved), null);
  await mode(t.view);
  assert.deepEqual(namesOf("Gojek"), ["App", "Old"]);
  assert.ok(within(profileRow("Gojek", "App")).getByText(t.disabled));
  assert.deepEqual(namesOf("J&T Express"), ["Default"], "the other Default stays");
});

test("another profile opens from the list in one press; unsaved changes ask first, also on View", async () => {
  backend();
  let discard = false;
  const asked = answerQuestions(() => (discard ? "other" : "cancel"));
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  await mode(t.edit);
  await fireEvent.click(within(list()).getByRole("button", { name: `Old ${t.disabled}` }));
  assert.equal(asked.length, 0, "nothing typed, nothing asked");
  await waitFor(() => heading(t.profileTitle("Gojek", "Old")));
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Old");

  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "Older" } });
  await fireEvent.click(line("Default"));
  await waitFor(() => assert.deepEqual(asked[0], texts.askUnsaved(null, true)));
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Older", "kept when not discarded");
  await mode(t.view);
  await waitFor(() => assert.equal(asked.length, 2));
  assert.ok(form(), "View asks too");
  discard = true;
  await fireEvent.click(line("Default"));
  await waitFor(() => heading(t.profileTitle("Gojek", "Default")));
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Default");

  await mode(t.view);
  assert.equal(form(), null);
  assert.ok(table(), "the table is back");
});

test("a logo is edited by its hash: forgotten with ×, added to another profile; Delete asks first; a + names a courier's first profile Default", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  assert.equal(screen.queryByText("0123456789abcdef"), null, "viewed, the hash is not shown");
  await mode(t.edit);
  await fireEvent.click(line("Default", 1));
  const hash = within(form()).getByRole("textbox", { name: t.hash });
  assert.equal(hash.value, "0123456789abcdef", "editing, it is");
  const save = within(form()).getByRole("button", { name: cw.save });
  await fireEvent.input(hash, { target: { value: "0123" } });
  assert.ok(within(form()).getByText(t.notHash));
  assert.equal(save.disabled, true, "not a hash: nothing to save");
  const move = within(form()).getByRole("combobox", { name: t.moveTo });
  assert.deepEqual([move.disabled, move.title], [true, t.moveOff], "nor to move");
  await fireEvent.input(hash, { target: { value: "0123456789abcdef" } });
  await fireEvent.click(within(hash.closest(".rows")).getByRole("button", { name: t.remove }));
  assert.equal(within(form()).queryByRole("textbox", { name: t.hash }), null);
  await fireEvent.click(save);
  await waitFor(() => assert.equal(sent(calls, "profile_change").length, 1));
  assert.deepEqual(sent(calls, "profile_change")[0].edit.logos, []);
  assert.ok(within(form()).getByText(pw.logos), "with none, + Add is still there");

  await fireEvent.click(within(list()).getByRole("button", { name: `Old ${t.disabled}` }));
  assert.equal(within(form()).getByRole("switch").getAttribute("aria-checked"), "false");
  const adds = () => within(form()).getAllByRole("button", { name: t.addEntry });
  await fireEvent.click(adds()[adds().length - 1]);
  await fireEvent.input(within(form()).getByRole("textbox", { name: t.hash }), { target: { value: " 0123456789ABCDEF " } });
  await fireEvent.input(within(form()).getAllByRole("textbox", { name: t.description }).at(-1), {
    target: { value: " red J&T " },
  });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(sent(calls, "profile_change").length, 2));
  assert.deepEqual(sent(calls, "profile_change")[1].edit.logos, [{ hash: "0123456789abcdef", description: "red J&T" }]);
  await fireEvent.click(within(form()).getByRole("button", { name: pw.delete }));
  await waitFor(() => heading(t.profileTitle("Gojek", "Default")));
  assert.deepEqual(asked[0], pw.askDelete("Gojek", "Old", 1));
  assert.deepEqual(sent(calls, "profile_delete"), [{ courier: "gojek", name: "Old" }]);

  await fireEvent.click(addIn("Kurir Kilat"));
  assert.ok(heading(t.profileTitle("Kurir Kilat", t.newProfile)));
  assert.ok(within(list()).getByText(t.newProfile), "the new one shows under its courier");
  assert.equal(within(form()).queryByRole("button", { name: pw.delete }), null);
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Default", "its first is Default");
  assert.equal(within(form()).getByRole("combobox").value, "kilat");
  assert.equal(within(form()).getByRole("button", { name: cw.save }).disabled, false, "a new one saves as it opens");
  assert.equal(within(form()).queryByText(t.unsaved), null, "nothing typed yet");
  await fireEvent.click(within(form()).getAllByRole("button", { name: t.addEntry })[0]);
  await fireEvent.input(within(form()).getByRole("textbox", { name: t.pattern }), { target: { value: "KL\\d{8}" } });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => heading(t.profileTitle("Kurir Kilat", "Default")));
  assert.deepEqual(sent(calls, "profile_add"), [
    { edit: profile("Default", "kilat", { tracking_ids: [rule(null, "", "KL\\d{8}")] }) },
  ]);

  await fireEvent.click(addIn("J&T Express"));
  assert.ok(heading(t.profileTitle("J&T Express", t.newProfile)));
  assert.equal(addIn("J&T Express").title, t.addProfile, "the + says what it adds on hover");
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "", "it has a Default already");
  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "Web" } });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => heading(t.profileTitle("J&T Express", "Web")));
  await mode(t.view);
  assert.deepEqual(namesOf("J&T Express"), ["Default", "Web"]);
});

test("Move to gives a logo to another courier at once, its note with it; unsaved changes ask first", async () => {
  const calls = backend();
  const asked = answerQuestions(() => "other");
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  await mode(t.edit);
  await fireEvent.click(line("Default", 1));
  assert.ok(heading(t.profileTitle("J&T Express", "Default")));
  const move = within(form()).getByRole("combobox", { name: t.moveTo });
  const options = [...move.querySelectorAll("option")].map((option) => option.textContent);
  assert.deepEqual(options, [t.moveTo, "Gojek", texts.logo.notCourier], "every other profile that is on, then Not a courier");
  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "Changed" } });
  move.value = "0";
  await fireEvent.change(move);
  await waitFor(() => assert.equal(sent(calls, "logo_move").length, 1));
  assert.deepEqual(asked[0], texts.askUnsaved(null, true), "the unsaved name asked about first");
  assert.deepEqual(sent(calls, "logo_move")[0], {
    hash: "0123456789abcdef",
    to: { kind: "profile", courier: "gojek", name: "Default" },
  });
  await waitFor(() => assert.equal(within(form()).queryByRole("textbox", { name: t.hash }), null));
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Default", "drawn again as written");

  await fireEvent.click(line(t.notCouriersItem));
  const strips = within(form()).getAllByRole("combobox", { name: t.moveTo });
  const choices = [...strips[0].querySelectorAll("option")].map((option) => option.textContent);
  assert.deepEqual(choices, [t.moveTo, "J&T Express", "Gojek"], "a strip goes to a courier, in the logo question's order");
});

test("empty rules: the profiles' table says a courier comes first, the images that are not couriers are counted at 0, and Edit opens them", async () => {
  backend({ ...rules(), couriers: [], profiles: [], not_couriers: [] });
  render(ParseRulesScreen);
  await screen.findByRole("tab", { name: t.couriers, selected: true });
  await tab(t.profiles);
  await screen.findByText((_, cell) => cell?.tagName === "TD" && cell.textContent === `${t.noCouriers} ${t.noCouriersLink}.`);
  assert.ok(screen.getByText(t.notCouriers(0)), "counted, though none is written");
  const edit = screen.getByRole("radio", { name: t.edit });
  assert.equal(edit.disabled, false, "Edit is not greyed with no courier");
  await mode(t.edit);
  assert.ok(heading(t.notCouriersItem), "the one list there is to edit opens");
  assert.equal(line(t.notCouriersItem).getAttribute("aria-current"), "true");
  await mode(t.view);
  await fireEvent.click(screen.getByRole("button", { name: t.noCouriersLink }));
  await screen.findByRole("tab", { name: t.couriers, selected: true });
});

test("the images that are not couriers: counted under the table, no button; edited from the end of the profiles' list", async () => {
  const calls = backend();
  answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  const counted = screen.getByText(t.notCouriers(2)).closest(".row");
  assert.equal(within(counted).queryByRole("button"), null, "a viewed table has no button");
  assert.equal(screen.queryByText("1111111111111111"), null);

  await mode(t.edit);
  await fireEvent.click(line(t.notCouriersItem));
  assert.ok(heading(t.notCouriersItem));
  assert.equal(line(t.notCouriersItem).getAttribute("aria-current"), "true");
  const hashes = () => within(form()).getAllByRole("textbox", { name: t.hash }).map((box) => box.value);
  assert.deepEqual(hashes(), ["1111111111111111", "2222222222222222"]);
  await fireEvent.click(within(form()).getAllByRole("button", { name: t.remove })[0]);
  await fireEvent.input(within(form()).getAllByRole("textbox", { name: t.description })[0], { target: { value: "Shopee" } });
  await fireEvent.click(within(form()).getByRole("button", { name: t.addEntry }));
  await fireEvent.input(within(form()).getAllByRole("textbox", { name: t.hash })[1], {
    target: { value: "3333333333333333" },
  });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(sent(calls, "parse_list_write").length, 1));
  assert.deepEqual(sent(calls, "parse_list_write")[0].edit, {
    kind: "not_courier",
    entries: [
      { hash: "2222222222222222", description: "Shopee" },
      { hash: "3333333333333333", description: "" },
    ],
  });
  assert.deepEqual(hashes(), ["2222222222222222", "3333333333333333"], "drawn again as saved");

  await fireEvent.click(line("Default"));
  assert.ok(heading(t.profileTitle("Gojek", "Default")), "a profile opens in its place");
  await fireEvent.click(line(t.notCouriersItem));
  await fireEvent.keyDown(window, { key: "Escape" });
  assert.ok(screen.getByText(t.notCouriers(2)), "Esc: the table again");
});
