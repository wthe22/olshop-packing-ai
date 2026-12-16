// @vitest-environment jsdom
// The Parse rules page drawn and pressed: the couriers with their label profiles counted, **Change**
// renaming one, **Add** making one with its profile, **Delete** asked first and greyed while a sort
// rule picks it; each label profile with its clues, its form sending what the owner changed and
// keeping each row's place in the file, a logo forgotten, Off, Delete; the images that are not
// couriers forgotten; the ordered lists written whole; read-only mode. The back end is faked;
// nothing is written.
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

const group = (heading) => screen.getByRole("heading", { name: heading }).closest("section");
const row = (heading, name) => within(group(heading)).getByText(name).closest(".row");
const sent = (calls, command) => calls.filter((call) => call.command === command).map((call) => call.args);

test("couriers count their profiles; Change renames one, Add makes one with its profile, Delete asks first", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByRole("heading", { name: t.couriers });
  assert.ok(within(row(t.couriers, "Gojek")).getByText(t.profileCount(2)));
  assert.ok(within(row(t.couriers, "Kurir Kilat")).getByText(t.profileCount(0)));

  await fireEvent.click(within(row(t.couriers, "Kurir Kilat")).getByRole("button", { name: t.change }));
  let dialog = screen.getByRole("dialog", { name: cw.changeTitle("Kurir Kilat") });
  assert.equal(within(dialog).getAllByRole("textbox").length, 1, "a courier's form is its name alone");
  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(screen.queryByRole("dialog"), null, "Esc closes the form only");

  await fireEvent.click(within(row(t.couriers, "Kurir Kilat")).getByRole("button", { name: t.change }));
  dialog = screen.getByRole("dialog");
  await fireEvent.input(within(dialog).getByRole("textbox"), { target: { value: "Kilat" } });
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await within(group(t.couriers)).findByText("Kilat");
  assert.deepEqual(sent(calls, "courier_rename"), [{ code: "kilat", name: "Kilat" }]);

  await fireEvent.click(within(group(t.couriers)).getByRole("button", { name: t.add }));
  const added = screen.getByRole("dialog", { name: cw.newTitle });
  const [name, form] = within(added).getAllByRole("textbox");
  await fireEvent.input(name, { target: { value: "JNE" } });
  await fireEvent.input(form, { target: { value: "TG\\d{10}" } });
  await fireEvent.click(within(added).getByRole("button", { name: cw.save }));
  await within(group(t.profiles)).findByText("JNE");
  assert.deepEqual(sent(calls, "courier_add"), [{ edit: { name: "JNE", tracking_id: "TG\\d{10}" } }]);

  await fireEvent.click(within(row(t.couriers, "Gojek")).getByRole("button", { name: t.change }));
  dialog = screen.getByRole("dialog");
  const remove = within(dialog).getByRole("button", { name: cw.delete });
  assert.equal(remove.disabled, true, "a sort rule picks it");
  assert.equal(remove.title, cw.picked("harian"));
  await fireEvent.keyDown(window, { key: "Escape" });

  await fireEvent.click(within(row(t.couriers, "J&T Express")).getByRole("button", { name: t.change }));
  await fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: cw.delete }));
  await waitFor(() => assert.equal(screen.queryByRole("dialog"), null));
  assert.deepEqual(asked[0], cw.askDelete("J&T Express", "jnt", 1));
  assert.equal(within(group(t.profiles)).queryByText("J&T Express"), null, "its profile goes too");
});

test("a profile shows its clues; its form sends what was changed and keeps each row's place", async () => {
  const calls = backend();
  render(ParseRulesScreen);
  await screen.findByRole("heading", { name: t.profiles });
  const gojek = row(t.profiles, "Gojek");
  assert.ok(within(gojek).getByText(`${t.after("Kode Pengambilan")} [A-Z]{2}\\d{4}`));
  assert.ok(within(gojek).getByText(`· ${t.keywords(["GKS"])}`));
  assert.ok(within(row(t.profiles, "J&T Express")).getByText(`· ${t.logos(1)}`));
  assert.ok(within(row(t.profiles, "Gojek old")).getByText(t.off));
  assert.ok(within(row(t.profiles, "Gojek old")).getByText(t.noForm));

  await fireEvent.click(within(gojek).getByRole("button", { name: t.change }));
  const dialog = screen.getByRole("dialog", { name: pw.changeTitle("Gojek") });
  const name = within(dialog).getByRole("textbox", { name: pw.name });
  assert.equal(name.value, "Gojek");
  const [caption] = within(dialog).getAllByRole("textbox", { name: t.readAfter });
  assert.equal(caption.value, "Kode Pengambilan");
  await fireEvent.click(within(dialog).getAllByRole("button", { name: t.addEntry })[0]);
  const patterns = within(dialog).getAllByRole("textbox", { name: t.pattern });
  await fireEvent.input(patterns[1], { target: { value: "GK\\d{8}" } });
  await fireEvent.click(within(dialog).getAllByRole("button", { name: t.up })[1]);
  await fireEvent.input(within(dialog).getAllByRole("textbox", { name: t.pattern })[1], {
    target: { value: "[A-Z]{2}\\d{4" },
  });
  assert.ok(within(dialog).getByText(t.notRegex));
  assert.equal(within(dialog).getByRole("button", { name: cw.save }).disabled, true);
  await fireEvent.input(within(dialog).getAllByRole("textbox", { name: t.pattern })[1], {
    target: { value: "[A-Z]{2}\\d{4}" },
  });
  await fireEvent.click(within(dialog).getByRole("radio", { name: pw.off }));

  await fireEvent.input(name, { target: { value: "J&T Express" } });
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await within(dialog).findByText('There is already a profile "J&T Express".');
  await fireEvent.input(name, { target: { value: "Gojek app" } });
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(screen.queryByRole("dialog"), null));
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
  assert.ok(within(row(t.profiles, "Gojek app")).getByText(t.off));
});

test("a logo is forgotten with ×; Delete asks first; Add makes a profile; not couriers forgotten", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByRole("heading", { name: t.profiles });
  await fireEvent.click(within(row(t.profiles, "J&T Express")).getByRole("button", { name: t.change }));
  let dialog = screen.getByRole("dialog");
  const logo = within(dialog).getByRole("textbox", { name: pw.logo(1) });
  assert.equal(within(dialog).queryByText("0123456789abcdef"), null, "the hash is not shown");
  await fireEvent.input(logo, { target: { value: "red J&T" } });
  await fireEvent.click(within(dialog).getByRole("button", { name: pw.forget }));
  assert.equal(within(dialog).queryByRole("textbox", { name: pw.logo(1) }), null);
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(screen.queryByRole("dialog"), null));
  assert.deepEqual(sent(calls, "profile_change")[0].edit.logos, []);

  await fireEvent.click(within(row(t.profiles, "Gojek old")).getByRole("button", { name: t.change }));
  dialog = screen.getByRole("dialog");
  assert.equal(within(dialog).queryByText(pw.logos), null, "no logos, no logo part");
  await fireEvent.click(within(dialog).getByRole("button", { name: pw.delete }));
  await waitFor(() => assert.equal(screen.queryByRole("dialog"), null));
  assert.deepEqual(asked[0], pw.askDelete("Gojek old"));
  assert.deepEqual(sent(calls, "profile_delete"), [{ name: "Gojek old" }]);

  await fireEvent.click(within(group(t.profiles)).getByRole("button", { name: t.add }));
  dialog = screen.getByRole("dialog", { name: pw.newTitle });
  assert.equal(within(dialog).queryByRole("button", { name: pw.delete }), null);
  await fireEvent.input(within(dialog).getByRole("textbox", { name: pw.name }), { target: { value: "Gojek web" } });
  await fireEvent.change(within(dialog).getByRole("combobox"), { target: { value: "gojek" } });
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await within(group(t.profiles)).findByText("Gojek web");
  assert.deepEqual(sent(calls, "profile_add"), [{ edit: profile("Gojek web", "gojek") }]);

  await fireEvent.click(within(row(t.profiles, t.notCouriers(5))).getByRole("button", { name: t.forget }));
  await waitFor(() => assert.equal(screen.queryByText(t.notCouriers(5)), null));
  assert.deepEqual(asked[1], t.askForgetNot(5));
});

test("a list form writes the list whole and in order, and shows a refusal in place", async () => {
  const calls = backend();
  render(ParseRulesScreen);
  await screen.findByText("In transit by %d/%m/%Y · Batas Kirim %d-%m-%Y");
  await fireEvent.click(within(group(t.shipBy)).getByRole("button", { name: t.change }));
  let dialog = screen.getByRole("dialog", { name: t.lists.ship_by.title });
  const [format] = within(dialog).getAllByRole("textbox", { name: t.format });
  assert.equal(format.value, "%d/%m/%Y");
  await fireEvent.input(format, { target: { value: "(%d" } });
  assert.equal(within(dialog).queryByText(t.notRegex), null, "a date format is no regex");
  await fireEvent.click(within(dialog).getAllByRole("button", { name: t.remove })[0]);
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await screen.findByText("Batas Kirim %d-%m-%Y");
  assert.deepEqual(sent(calls, "parse_list_write"), [
    { edit: { kind: "ship_by", entries: [{ origin: 1, caption: "Batas Kirim", format: "%d-%m-%Y", description: "" }] } },
  ]);

  await fireEvent.click(within(group(t.orderId)).getByRole("button", { name: t.change }));
  dialog = screen.getByRole("dialog", { name: t.lists.order_id.title });
  await fireEvent.click(within(dialog).getAllByRole("button", { name: t.down })[0]);
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await screen.findByText("No. Pesanan \\d{6}[0-9A-Z]{8} · 5\\d{17}");
  assert.deepEqual(sent(calls, "parse_list_write")[1].edit.entries, [
    rule(1, "No. Pesanan", "\\d{6}[0-9A-Z]{8}"),
    rule(0, "", "5\\d{17}"),
  ]);

  await fireEvent.click(within(group(t.packingList)).getByRole("button", { name: t.change }));
  const packing = screen.getByRole("dialog", { name: t.lists.packing_list.title });
  await fireEvent.click(within(packing).getByRole("button", { name: t.remove }));
  await fireEvent.click(within(packing).getByRole("button", { name: cw.save }));
  await within(packing).findByText("Keep at least one.");

  await fireEvent.keyDown(window, { key: "Escape" });
  await fireEvent.click(within(group(t.orderId)).getByRole("button", { name: t.change }));
  dialog = screen.getByRole("dialog");
  await fireEvent.input(within(dialog).getAllByRole("textbox", { name: t.pattern })[0], { target: { value: "5\\d{17" } });
  assert.ok(within(dialog).getByText(t.notRegex));
  assert.equal(within(dialog).getByRole("button", { name: cw.save }).disabled, true);
});

test("read-only, every button is off", async () => {
  backend();
  access.readOnly = true;
  try {
    render(ParseRulesScreen);
    await screen.findByText("Kurir Kilat");
    for (const button of screen.getAllByRole("button")) assert.equal(button.disabled, true, button.textContent);
  } finally {
    access.readOnly = false;
  }
});
