// @vitest-environment jsdom
// The Parse rules page drawn and pressed: a tab each part. The couriers' table with the label
// profiles that name each, a courier's row opening its form in place of the table, **+ New courier**
// making one with its profile, **Delete** asked first and greyed while a sort rule picks it; the
// profiles' table, each courier with its profiles under it, several named *Default*, a disabled one
// marked, a profile's row opening its form beside every courier and profile, the switch on top,
// **Reset**, sending what the owner changed and keeping each row's place in the file, a logo
// forgotten, Delete, **+ Add** under a courier; the images that are not couriers forgotten; the ordered
// lists edited in their tabs and written whole; a tab left, or another profile opened, with unsaved
// changes asking first; read-only mode. The back end is faked; nothing is written.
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
      profile("Default", "jnt", {
        tracking_ids: [rule(0, "", "J[XY]\\d{10}")],
        keywords: ["jet.co.id"],
        logos: [{ hash: "0123456789abcdef", description: "" }],
      }),
      profile("Default", "gojek", {
        tracking_ids: [rule(0, "Kode Pengambilan", "[A-Z]{2}\\d{4}", "pickup code")],
        keywords: ["GKS"],
      }),
      profile("Old", "gojek", { enabled: false }),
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

// A fake back end that keeps the rules each write makes. A profile is found by its courier and name.
function backend() {
  let now = rules();
  const same = (p, courier, name) => p.courier_code === courier && p.name === name;
  const calls = useBackend({
    parse_rules: () => now,
    courier_rename: ({ code, name }) =>
      (now = { ...now, couriers: now.couriers.map((c) => (c.code === code ? { ...c, name } : c)) }),
    courier_add: ({ edit }) =>
      (now = {
        ...now,
        couriers: [...now.couriers, { code: "jne", name: edit.name, picked_by: null }],
        profiles: [...now.profiles, profile("Default", "jne")],
      }),
    courier_delete: ({ code }) =>
      (now = {
        ...now,
        couriers: now.couriers.filter((c) => c.code !== code),
        profiles: now.profiles.filter((p) => p.courier_code !== code),
      }),
    profile_change: ({ courier, name, edit }) => {
      const taken = now.profiles.some((p) => same(p, edit.courier_code, edit.name) && !same(p, courier, name));
      if (taken) throw `There is already a profile "${edit.name}".`;
      return (now = { ...now, profiles: now.profiles.map((p) => (same(p, courier, name) ? edit : p)) });
    },
    profile_add: ({ edit }) => (now = { ...now, profiles: [...now.profiles, edit] }),
    profile_delete: ({ courier, name }) =>
      (now = { ...now, profiles: now.profiles.filter((p) => !same(p, courier, name)) }),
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
const form = () => document.querySelector("form.form-card");
const table = () => document.querySelector("table");
const tree = () => screen.queryByRole("navigation", { name: t.profiles });

// The couriers' table: the row a courier's name opens.
const courierRow = (name) => screen.getByRole("button", { name }).closest("tr");

// The profiles' table: a courier's row and the rows of its profiles.
function group(courier) {
  const head = [...document.querySelectorAll("tr.courier th")].find((th) => th.childNodes[0]?.textContent === courier);
  assert.ok(head, `a courier ${courier}`);
  return head.closest("tbody");
}

// A profile's row in its courier's group.
const profileRow = (courier, name) => within(group(courier)).getByRole("button", { name }).closest("tr");

// The names of a courier's profiles, in the table's order.
const namesOf = (courier) =>
  [...group(courier).querySelectorAll("tr.profile .row-open")].map((button) => button.textContent);

test("couriers name their profiles; a row opens its form in place, New courier makes one, Delete asks first", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByRole("tab", { name: t.couriers, selected: true });
  await screen.findByText("Kurir Kilat");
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
  assert.equal(screen.queryByRole("button", { name: "Change" }), null, "the row is pressed, no Change");

  await fireEvent.click(screen.getByRole("button", { name: "Kurir Kilat" }));
  assert.equal(screen.queryByRole("dialog"), null, "no dialog over the page");
  assert.equal(table(), null, "the form stands in place of the table");
  assert.equal(within(form()).getAllByRole("textbox").length, 1, "a courier's form is its name alone");
  assert.equal(within(form()).getByRole("button", { name: cw.save }).disabled, true, "nothing changed yet");
  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(form(), null, "Esc closes the form only");
  assert.ok(table());

  await fireEvent.click(screen.getByRole("button", { name: "Kurir Kilat" }));
  await fireEvent.input(within(form()).getByRole("textbox"), { target: { value: "Kilat" } });
  assert.ok(within(form()).getByText(t.unsaved));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => courierRow("Kilat"));
  assert.deepEqual(sent(calls, "courier_rename"), [{ code: "kilat", name: "Kilat" }]);

  await fireEvent.click(screen.getByRole("button", { name: t.newCourier }));
  const [name, pattern] = within(form()).getAllByRole("textbox");
  assert.equal(within(form()).queryByRole("button", { name: cw.delete }), null);
  await fireEvent.input(name, { target: { value: "JNE" } });
  await fireEvent.input(pattern, { target: { value: "TG\\d{10}" } });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => courierRow("JNE"));
  assert.deepEqual(sent(calls, "courier_add"), [{ edit: { name: "JNE", tracking_id: "TG\\d{10}" } }]);
  assert.ok(within(courierRow("JNE")).getByText("Default"), "a new courier's profile is Default");

  await fireEvent.click(screen.getByRole("button", { name: "Gojek" }));
  const remove = within(form()).getByRole("button", { name: cw.delete });
  assert.equal(remove.disabled, true, "a sort rule picks it");
  assert.equal(remove.title, cw.picked("harian"));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.cancel }));

  await fireEvent.click(screen.getByRole("button", { name: "J&T Express" }));
  await fireEvent.click(within(form()).getByRole("button", { name: cw.delete }));
  await waitFor(() => assert.equal(form(), null));
  assert.deepEqual(asked[0], cw.askDelete("J&T Express", "jnt", 1));
  await tab(t.profiles);
  assert.equal(
    [...document.querySelectorAll("tr.courier th")].some((th) => th.textContent.startsWith("J&T Express")),
    false,
    "its profiles go too",
  );
});

test("the profiles' table: each courier over its profiles, a tracking ID as its words and its pattern", async () => {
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
  assert.equal(profileRow("J&T Express", "Default").querySelector("td.ids .caption"), null, "read anywhere");
  assert.deepEqual(
    [...gojek.querySelectorAll(".chip")].map((chip) => chip.textContent),
    ["GKS"],
  );
  assert.equal(profileRow("J&T Express", "Default").querySelector("td.num").textContent, "1", "its logos counted");
  assert.ok(within(profileRow("Gojek", "Old")).getByText(t.disabled));
  assert.equal(within(gojek).queryByText(t.disabled), null);
  assert.equal(screen.queryByRole("button", { name: "Change" }), null, "the row is pressed, no Change");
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
  await fireEvent.click(within(group("J&T Express")).getByRole("button", { name: "Web" }));
  await waitFor(() => assert.ok(tree()));
  assert.deepEqual(
    within(tree())
      .getAllByRole("button")
      .map((button) => button.textContent),
    sorted,
    "beside the form",
  );
});

test("a profile's row opens its form beside every profile, its switch on top; Reset; it sends what was changed", async () => {
  const calls = backend();
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);

  await fireEvent.click(within(group("Gojek")).getByRole("button", { name: "Default" }));
  assert.equal(screen.queryByRole("dialog"), null, "no dialog over the page");
  assert.equal(table(), null, "the form stands in place of the table");
  assert.ok(screen.getByRole("heading", { name: t.profileTitle("Gojek", "Default") }));
  const chosen = within(tree())
    .getAllByRole("button")
    .filter((one) => one.getAttribute("aria-current"));
  assert.equal(chosen.length, 1);
  assert.equal(chosen[0].textContent, "Default");
  assert.ok(
    within(tree()).getByText("Gojek").compareDocumentPosition(chosen[0]) & Node.DOCUMENT_POSITION_FOLLOWING,
    "the one open is Gojek's, not J&T Express's",
  );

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

  await fireEvent.input(name, { target: { value: "Old" } });
  await fireEvent.click(within(edit).getByRole("button", { name: cw.save }));
  await within(edit).findByText('There is already a profile "Old".');
  await fireEvent.input(name, { target: { value: "App" } });
  await fireEvent.click(within(edit).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(form(), null));
  assert.deepEqual(sent(calls, "profile_change")[1], {
    courier: "gojek",
    name: "Default",
    edit: {
      name: "App",
      courier_code: "gojek",
      enabled: false,
      logos: [],
      tracking_ids: [rule(null, "", "GK\\d{8}"), rule(0, "Kode Pengambilan", "[A-Z]{2}\\d{4}", "pickup code")],
      keywords: ["GKS"],
    },
  });
  assert.ok(table(), "Save brings the table back");
  assert.deepEqual(namesOf("Gojek"), ["App", "Old"]);
  assert.ok(within(profileRow("Gojek", "App")).getByText(t.disabled));
  assert.deepEqual(namesOf("J&T Express"), ["Default"], "the other Default stays");
});

test("another profile opens from the tree in one press; unsaved changes ask first; Cancel brings the table back", async () => {
  backend();
  let discard = false;
  const asked = answerQuestions(() => discard);
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  await fireEvent.click(within(group("J&T Express")).getByRole("button", { name: "Default" }));
  await fireEvent.click(within(tree()).getByRole("button", { name: `Old ${t.disabled}` }));
  assert.equal(asked.length, 0, "nothing typed, nothing asked");
  await waitFor(() => screen.getByRole("heading", { name: t.profileTitle("Gojek", "Old") }));
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Old");

  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "Older" } });
  const [jnt] = within(tree()).getAllByRole("button", { name: "Default" });
  await fireEvent.click(jnt);
  await waitFor(() => assert.deepEqual(asked[0], t.askDiscard));
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Older", "kept when not discarded");
  discard = true;
  await fireEvent.click(jnt);
  await waitFor(() => screen.getByRole("heading", { name: t.profileTitle("J&T Express", "Default") }));
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Default");

  await fireEvent.click(within(form()).getByRole("button", { name: cw.cancel }));
  assert.equal(form(), null);
  assert.ok(table(), "the table is back");
});

test("a logo is forgotten with ×; Delete asks first; Add under a courier names its first profile Default; not couriers forgotten", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  await fireEvent.click(within(group("J&T Express")).getByRole("button", { name: "Default" }));
  const logo = within(form()).getByRole("textbox", { name: pw.logo(1) });
  assert.equal(within(form()).queryByText("0123456789abcdef"), null, "the hash is not shown");
  await fireEvent.input(logo, { target: { value: "red J&T" } });
  await fireEvent.click(within(form()).getByRole("button", { name: pw.forget }));
  assert.equal(within(form()).queryByRole("textbox", { name: pw.logo(1) }), null);
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(form(), null));
  assert.deepEqual(sent(calls, "profile_change")[0].edit.logos, []);

  await fireEvent.click(within(group("Gojek")).getByRole("button", { name: "Old" }));
  assert.equal(within(form()).getByRole("switch").getAttribute("aria-checked"), "false");
  assert.equal(within(form()).queryByText(pw.logos), null, "no logos, no logo part");
  await fireEvent.click(within(form()).getByRole("button", { name: pw.delete }));
  await waitFor(() => assert.equal(form(), null));
  assert.deepEqual(asked[0], pw.askDelete("Gojek", "Old"));
  assert.deepEqual(sent(calls, "profile_delete"), [{ courier: "gojek", name: "Old" }]);

  await fireEvent.click(within(group("Kurir Kilat")).getByRole("button", { name: t.add }));
  assert.ok(screen.getByRole("heading", { name: t.profileTitle("Kurir Kilat", t.newProfile) }));
  assert.ok(within(tree()).getByText(t.newProfile), "the new one shows under its courier");
  assert.equal(within(form()).queryByRole("button", { name: pw.delete }), null);
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Default", "its first is Default");
  assert.equal(within(form()).getByRole("combobox").value, "kilat");
  await fireEvent.click(within(form()).getAllByRole("button", { name: t.addEntry })[0]);
  await fireEvent.input(within(form()).getByRole("textbox", { name: t.pattern }), { target: { value: "KL\\d{8}" } });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.deepEqual(namesOf("Kurir Kilat"), ["Default"]));
  assert.deepEqual(sent(calls, "profile_add"), [
    { edit: profile("Default", "kilat", { tracking_ids: [rule(null, "", "KL\\d{8}")] }) },
  ]);

  await fireEvent.click(within(group("J&T Express")).getByRole("button", { name: t.add }));
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "", "it has a Default already");
  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "Web" } });
  await fireEvent.click(within(form()).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.deepEqual(namesOf("J&T Express"), ["Default", "Web"]));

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
  await fireEvent.click(within(form()).getByRole("button", { name: t.reset }));
  assert.equal(within(form()).getAllByRole("textbox").length, 1, "Reset draws the list as written");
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
  await tab(t.profiles);
  await fireEvent.click(within(group("Gojek")).getByRole("button", { name: "Default" }));
  await tab(t.couriers);
  assert.equal(asked.length, 0, "nothing typed, nothing asked");
  assert.equal(form(), null);
  await tab(t.profiles);
  await fireEvent.click(within(group("Gojek")).getByRole("button", { name: "Default" }));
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
