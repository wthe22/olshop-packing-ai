// @vitest-environment jsdom
// The Parse rules page drawn and pressed: a tab each part. The couriers' table with the label
// profiles that name each, **Change** renaming one in place of the table, **+ New courier** making one
// with its profile, **Delete** asked first and greyed while a sort rule picks it; the profiles' table,
// a disabled one marked, its form with the switch on top sending what the owner changed and keeping
// each row's place in the file, a logo forgotten, Delete; the images that are not couriers forgotten;
// the ordered lists edited in their tabs and written whole; a tab left with unsaved changes asking
// first; read-only mode. The back end is faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";
import { answerQuestions } from "./answers.mjs";

const { default: ParseRulesScreen } = await import("../src/lib/ParseRulesScreen.svelte");
const { texts } = await import("../src/texts.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");

const t = texts.parseRules;
const cw = texts.couriers;
const pw = texts.profiles;

const rule = (origin, caption, pattern, description = "") => ({ origin, caption, pattern, description });

const profile = (name, courier_code, more = {}) => ({
  name,
  courier_code,
  enabled: true,
  logos: [],
  tracking_ids: [],
  keywords: [],
  ...more,
});

function rules() {
  return {
    couriers: [
      { code: "jnt", name: "J&T Express", picked_by: null },
      { code: "gojek", name: "Gojek", picked_by: "harian" },
      { code: "kilat", name: "Kurir Kilat", picked_by: null },
    ],
    profiles: [
      profile("J&T Express", "jnt", {
        tracking_ids: [rule(0, "", "J[XY]\\d{10}")],
        keywords: ["jet.co.id"],
        logos: [{ hash: "0123456789abcdef", description: "" }],
      }),
      profile("Gojek", "gojek", {
        tracking_ids: [rule(0, "Kode Pengambilan", "[A-Z]{2}\\d{4}", "pickup code")],
        keywords: ["GKS"],
      }),
      profile("Gojek old", "gojek", { enabled: false }),
    ],
    not_couriers: 5,
    order_ids: [rule(0, "", "5\\d{17}"), rule(1, "No. Pesanan", "\\d{6}[0-9A-Z]{8}")],
    ship_by: [
      { origin: 0, caption: "In transit by", format: "%d/%m/%Y", description: "" },
      { origin: 1, caption: "Batas Kirim", format: "%d-%m-%Y", description: "" },
    ],
    packing_list: ["Packing List"],
  };
}

// A fake back end that keeps the rules each write makes.
function backend() {
  let now = rules();
  const calls = useBackend({
    parse_rules: () => now,
    courier_rename: ({ code, name }) =>
      (now = { ...now, couriers: now.couriers.map((c) => (c.code === code ? { ...c, name } : c)) }),
    courier_add: ({ edit }) =>
      (now = {
        ...now,
        couriers: [...now.couriers, { code: "jne", name: edit.name, picked_by: null }],
        profiles: [...now.profiles, profile(edit.name, "jne")],
      }),
    courier_delete: ({ code }) =>
      (now = {
        ...now,
        couriers: now.couriers.filter((c) => c.code !== code),
        profiles: now.profiles.filter((p) => p.courier_code !== code),
      }),
    profile_change: ({ name, edit }) => {
      if (edit.name === "J&T Express" && name !== edit.name) throw 'There is already a profile "J&T Express".';
      return (now = { ...now, profiles: now.profiles.map((p) => (p.name === name ? edit : p)) });
    },
    profile_add: ({ edit }) => (now = { ...now, profiles: [...now.profiles, edit] }),
    profile_delete: ({ name }) => (now = { ...now, profiles: now.profiles.filter((p) => p.name !== name) }),
    not_couriers_forget: () => (now = { ...now, not_couriers: 0 }),
    parse_list_write: ({ edit }) => {
      if (edit.entries.length === 0) throw "Keep at least one.";
      if (edit.kind === "ship_by") now = { ...now, ship_by: edit.entries };
      if (edit.kind === "order_id") now = { ...now, order_ids: edit.entries };
      return now;
    },
  });
  return calls;
}

const sent = (calls, command) => calls.filter((call) => call.command === command).map((call) => call.args);
const tab = (name) => fireEvent.click(screen.getByRole("tab", { name }));
// The row whose name is `name`, a tag beside it or not.
function row(name) {
  const cell = [...document.querySelectorAll("td.name")].find((one) => one.childNodes[0]?.textContent === name);
  assert.ok(cell, `a row named ${name}`);
  return cell.closest("tr");
}
const form = () => document.querySelector("form.form-card");
const table = () => document.querySelector("table");

test("couriers name their profiles; Change renames one in place, New courier makes one, Delete asks first", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByRole("tab", { name: t.couriers, selected: true });
  await screen.findByText("Kurir Kilat");
  const chips = [...row("Gojek").querySelectorAll(".chip")];
  assert.deepEqual(
    chips.map((chip) => [chip.textContent, chip.title]),
    [
      ["Gojek", ""],
      ["Gojek old", t.disabled],
    ],
    "a box each profile, the disabled one marked",
  );
  assert.ok(within(row("Kurir Kilat")).getByText(t.none));

  await fireEvent.click(within(row("Kurir Kilat")).getByRole("button", { name: t.change }));
  assert.equal(screen.queryByRole("dialog"), null, "no dialog over the page");
  assert.equal(table(), null, "the form stands in place of the table");
  assert.equal(within(form()).getAllByRole("textbox").length, 1, "a courier's form is its name alone");
  assert.equal(within(form()).getByRole("button", { name: cw.save }).disabled, true, "nothing changed yet");
  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(form(), null, "Esc closes the form only");
  assert.ok(table());

  await fireEvent.click(within(row("Kurir Kilat")).getByRole("button", { name: t.change }));
  await fireEvent.input(within(form()).getByRole("textbox"), { target: { value: "Kilat" } });
  assert.ok(within(form()).getByText(t.unsaved));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => row("Kilat"));
  assert.deepEqual(sent(calls, "courier_rename"), [{ code: "kilat", name: "Kilat" }]);

  await fireEvent.click(screen.getByRole("button", { name: t.newCourier }));
  const [name, pattern] = within(form()).getAllByRole("textbox");
  assert.equal(within(form()).queryByRole("button", { name: cw.delete }), null);
  await fireEvent.input(name, { target: { value: "JNE" } });
  await fireEvent.input(pattern, { target: { value: "TG\\d{10}" } });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => row("JNE"));
  assert.deepEqual(sent(calls, "courier_add"), [{ edit: { name: "JNE", tracking_id: "TG\\d{10}" } }]);

  await fireEvent.click(within(row("Gojek")).getByRole("button", { name: t.change }));
  const remove = within(form()).getByRole("button", { name: cw.delete });
  assert.equal(remove.disabled, true, "a sort rule picks it");
  assert.equal(remove.title, cw.picked("harian"));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.cancel }));

  await fireEvent.click(within(row("J&T Express")).getByRole("button", { name: t.change }));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.delete }));
  await waitFor(() => assert.equal(form(), null));
  assert.deepEqual(asked[0], cw.askDelete("J&T Express", "jnt", 1));
  await tab(t.profiles);
  assert.equal(screen.queryByText("J&T Express", { selector: "td.name" }), null, "its profile goes too");
});

test("a profile's form opens in place, its switch on top; it sends what was changed and keeps each row's place", async () => {
  const calls = backend();
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  assert.ok(within(row("Gojek")).getByText("Gojek", { selector: "td.wide" }));
  assert.ok(within(row("Gojek old")).getByText(t.disabled));
  assert.equal(within(row("Gojek")).queryByText(t.disabled), null);

  await fireEvent.click(within(row("Gojek")).getByRole("button", { name: t.change }));
  assert.equal(screen.queryByRole("dialog"), null, "no dialog over the page");
  const edit = form();
  const toggle = within(edit).getByRole("switch", { name: pw.enabled });
  assert.equal(toggle.getAttribute("aria-checked"), "true");
  assert.ok(within(edit).getByText(pw.enabledHint));
  assert.ok(
    toggle.compareDocumentPosition(within(edit).getByRole("textbox", { name: pw.name })) &
      Node.DOCUMENT_POSITION_FOLLOWING,
    "the switch stands before the fields",
  );
  const name = within(edit).getByRole("textbox", { name: pw.name });
  assert.equal(name.value, "Gojek");
  const [caption] = within(edit).getAllByRole("textbox", { name: t.readAfter });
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
  await fireEvent.click(toggle);
  assert.ok(within(edit).getByText(pw.disabled));
  assert.ok(within(edit).getByText(pw.disabledHint));

  await fireEvent.input(name, { target: { value: "J&T Express" } });
  await fireEvent.click(within(edit).getByRole("button", { name: cw.save }));
  await within(edit).findByText('There is already a profile "J&T Express".');
  await fireEvent.input(name, { target: { value: "Gojek app" } });
  await fireEvent.click(within(edit).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(form(), null));
  assert.deepEqual(sent(calls, "profile_change")[1], {
    name: "Gojek",
    edit: {
      name: "Gojek app",
      courier_code: "gojek",
      enabled: false,
      logos: [],
      tracking_ids: [rule(null, "", "GK\\d{8}"), rule(0, "Kode Pengambilan", "[A-Z]{2}\\d{4}", "pickup code")],
      keywords: ["GKS"],
    },
  });
  assert.ok(within(row("Gojek app")).getByText(t.disabled));
});

test("a logo is forgotten with ×; Delete asks first; New profile makes one, beside its courier's others; not couriers forgotten", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  await fireEvent.click(within(row("J&T Express")).getByRole("button", { name: t.change }));
  const logo = within(form()).getByRole("textbox", { name: pw.logo(1) });
  assert.equal(within(form()).queryByText("0123456789abcdef"), null, "the hash is not shown");
  await fireEvent.input(logo, { target: { value: "red J&T" } });
  await fireEvent.click(within(form()).getByRole("button", { name: pw.forget }));
  assert.equal(within(form()).queryByRole("textbox", { name: pw.logo(1) }), null);
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(form(), null));
  assert.deepEqual(sent(calls, "profile_change")[0].edit.logos, []);

  await fireEvent.click(within(row("Gojek old")).getByRole("button", { name: t.change }));
  assert.equal(within(form()).getByRole("switch").getAttribute("aria-checked"), "false");
  assert.equal(within(form()).queryByText(pw.logos), null, "no logos, no logo part");
  await fireEvent.click(within(form()).getByRole("button", { name: pw.delete }));
  await waitFor(() => assert.equal(form(), null));
  assert.deepEqual(asked[0], pw.askDelete("Gojek old"));
  assert.deepEqual(sent(calls, "profile_delete"), [{ name: "Gojek old" }]);

  await fireEvent.click(screen.getByRole("button", { name: t.newProfile }));
  assert.equal(within(form()).queryByRole("button", { name: pw.delete }), null);
  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "Gojek web" } });
  await fireEvent.change(within(form()).getByRole("combobox"), { target: { value: "gojek" } });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => row("Gojek web"));
  assert.deepEqual(sent(calls, "profile_add"), [{ edit: profile("Gojek web", "gojek") }]);

  await fireEvent.click(screen.getByRole("button", { name: t.newProfile }));
  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "J&T web" } });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => row("J&T web"));
  assert.deepEqual(
    [...document.querySelectorAll("td.name")].map((cell) => cell.textContent),
    ["J&T Express", "J&T web", "Gojek", "Gojek web"],
    "a courier's profiles stand together, in the couriers' order",
  );

  const forget = screen.getByText(t.notCouriers(5)).closest(".row");
  await fireEvent.click(within(forget).getByRole("button", { name: t.forget }));
  await waitFor(() => assert.equal(screen.queryByText(t.notCouriers(5)), null));
  assert.deepEqual(asked[1], t.askForgetNot(5));
});

test("a list is edited in its tab, written whole and in order, and a refusal shows over the foot", async () => {
  const calls = backend();
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.shipBy);
  assert.ok(screen.getByText(t.lists.ship_by.hint));
  const [format] = within(form()).getAllByRole("textbox", { name: t.format });
  assert.equal(format.value, "%d/%m/%Y");
  assert.equal(within(form()).getByRole("button", { name: cw.save }).disabled, true, "nothing changed yet");
  await fireEvent.input(format, { target: { value: "(%d" } });
  assert.equal(within(form()).queryByText(t.notRegex), null, "a date format is no regex");
  await fireEvent.click(within(form()).getAllByRole("button", { name: t.remove })[0]);
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(within(form()).getAllByRole("textbox", { name: t.format }).length, 1));
  assert.equal(within(form()).getByRole("textbox", { name: t.format }).value, "%d-%m-%Y");
  assert.equal(within(form()).queryByText(t.unsaved), null, "drawn as written");
  assert.deepEqual(sent(calls, "parse_list_write"), [
    { edit: { kind: "ship_by", entries: [{ origin: 1, caption: "Batas Kirim", format: "%d-%m-%Y", description: "" }] } },
  ]);

  await tab(t.orderId);
  await fireEvent.click(within(form()).getAllByRole("button", { name: t.down })[0]);
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(sent(calls, "parse_list_write").length, 2));
  assert.deepEqual(sent(calls, "parse_list_write")[1].edit.entries, [
    rule(1, "No. Pesanan", "\\d{6}[0-9A-Z]{8}"),
    rule(0, "", "5\\d{17}"),
  ]);

  await tab(t.packingList);
  await fireEvent.click(within(form()).getByRole("button", { name: t.remove }));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await within(form()).findByText("Keep at least one.");
  await fireEvent.click(within(form()).getByRole("button", { name: cw.cancel }));
  assert.equal(within(form()).getAllByRole("textbox").length, 1, "Cancel draws the list as written");
  assert.equal(within(form()).queryByText("Keep at least one."), null);

  await tab(t.orderId);
  await fireEvent.input(within(form()).getAllByRole("textbox", { name: t.pattern })[0], { target: { value: "5\\d{17" } });
  assert.ok(within(form()).getByText(t.notRegex));
  assert.equal(within(form()).getByRole("button", { name: cw.save }).disabled, true);
});

test("a tab left with unsaved changes asks first; no changes, no question", async () => {
  backend();
  let keep = true;
  const asked = answerQuestions(() => !keep);
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await fireEvent.click(within(row("Gojek")).getByRole("button", { name: t.change }));
  await tab(t.profiles);
  assert.equal(asked.length, 0, "nothing typed, nothing asked");
  assert.equal(form(), null);
  await fireEvent.click(within(row("Gojek")).getByRole("button", { name: t.change }));
  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "Gojek 2" } });
  await tab(t.orderId);
  assert.deepEqual(asked[0], t.askDiscard);
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Gojek 2", "kept on Cancel");
  await tab(t.profiles);
  assert.equal(asked.length, 2, "the tab itself asks too");
  keep = false;
  await tab(t.profiles);
  await waitFor(() => assert.equal(form(), null));
  assert.ok(table(), "the table is back");
});

test("read-only, the tabs work and every other button and box is off", async () => {
  backend();
  access.readOnly = true;
  try {
    render(ParseRulesScreen);
    await screen.findByText("Kurir Kilat");
    for (const name of [t.couriers, t.profiles, t.orderId, t.shipBy, t.packingList]) {
      await tab(name);
      assert.equal(screen.getByRole("tab", { name }).getAttribute("aria-selected"), "true");
      for (const button of screen.getAllByRole("button").filter((one) => one.getAttribute("role") !== "tab")) {
        assert.ok(button.matches(":disabled"), `${name}: ${button.textContent}`);
      }
      for (const box of screen.queryAllByRole("textbox")) assert.ok(box.matches(":disabled"), name);
    }
  } finally {
    access.readOnly = false;
  }
});
