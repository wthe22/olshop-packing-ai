// @vitest-environment jsdom
// The Parse rules page's lists drawn and pressed: the Order ID, ship-by and packing-list rules
// edited in their tabs, written whole and in order, a refusal shown over the foot, **Reset**; a tab
// left with unsaved changes asking first, **Edit** staying on from tab to tab; read-only mode, the
// tabs working and every other button and box off. The couriers and label profiles are in
// ParseRulesScreen.test.mjs. The back end is faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

import {
  rule,
  backend,
  sent,
  tab,
  form,
  mode,
  heading,
} from "./parseRulesKit.mjs";
import { answerQuestions } from "./answers.mjs";

const { default: ParseRulesScreen } = await import("../src/lib/ParseRulesScreen.svelte");
const { texts } = await import("../src/texts.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");

const t = texts.parseRules;
const cw = texts.couriers;
const pw = texts.profiles;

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

test("Item names: the separators with their spaces, written whole, the names behind the page following", async () => {
  const calls = backend();
  let followed = 0;
  render(ParseRulesScreen, { onItemNames: () => (followed += 1) });
  await screen.findByText("Kurir Kilat");
  await tab(t.itemNames);
  assert.ok(screen.getByText(t.lists.item_names.hint));
  const boxes = () => within(form()).queryAllByRole("textbox", { name: t.lists.item_names.title });
  const press = (name) => fireEvent.click(within(form()).getAllByRole("button", { name })[0]);
  assert.deepEqual(boxes().map((box) => box.value), [" | "]);
  await press(t.addEntry);
  assert.equal(within(form()).getByRole("button", { name: cw.save }).disabled, true, "an empty box is left out");
  await fireEvent.input(boxes()[1], { target: { value: "  " } });
  await press(cw.save);
  await within(form()).findByText(/only spaces/);
  assert.equal(followed, 0);
  await fireEvent.input(boxes()[1], { target: { value: " / " } });
  await press(cw.save);
  await waitFor(() => assert.equal(followed, 1));
  assert.deepEqual(sent(calls, "set_item_name_separators").at(-1), { separators: [" | ", " / "] });
  assert.equal(within(form()).queryByText(t.unsaved), null, "drawn as written");
  await press(t.remove);
  await press(t.remove);
  await press(cw.save);
  await waitFor(() => assert.equal(boxes().length, 0));
  assert.deepEqual(sent(calls, "set_item_name_separators").at(-1), { separators: [] });
});

test("a tab left with unsaved changes asks first; no changes, no question; Edit stays on across tabs", async () => {
  backend();
  let keep = true;
  const asked = answerQuestions(() => !keep);
  render(ParseRulesScreen);
  await screen.findByText("Kurir Kilat");
  await tab(t.profiles);
  await mode(t.edit);
  await tab(t.couriers);
  assert.equal(asked.length, 0, "nothing typed, nothing asked");
  assert.ok(heading("Gojek"), "editing, the tab opens its first, A–Z");
  await tab(t.profiles);
  await fireEvent.input(within(form()).getByRole("textbox", { name: pw.name }), { target: { value: "Jnt 2" } });
  await tab(t.orderId);
  assert.deepEqual(asked[0], t.askDiscard);
  assert.equal(within(form()).getByRole("textbox", { name: pw.name }).value, "Jnt 2", "kept when not discarded");
  keep = false;
  await tab(t.orderId);
  await waitFor(() => assert.ok(screen.getByText(t.lists.order_id.hint)));
  assert.equal(screen.queryByRole("radio", { name: t.view }), null, "a list has no table to view");
});

test("read-only, the tabs work and every other button and box is off", async () => {
  backend();
  access.readOnly = true;
  try {
    render(ParseRulesScreen);
    await screen.findByText("Kurir Kilat");
    for (const name of [t.couriers, t.profiles, t.orderId, t.shipBy, t.packingList, t.itemNames]) {
      await tab(name);
      assert.equal(screen.getByRole("tab", { name }).getAttribute("aria-selected"), "true");
      const edit = screen.queryByRole("radio", { name: t.edit });
      if (edit) assert.ok(edit.matches(":disabled"), `${name}: Edit`);
      const free = (one) => one.getAttribute("role") !== "tab" && one.getAttribute("role") !== "radio";
      for (const button of screen.queryAllByRole("button").filter(free)) {
        assert.ok(button.matches(":disabled"), `${name}: ${button.textContent}`);
      }
      for (const box of screen.queryAllByRole("textbox")) assert.ok(box.matches(":disabled"), name);
    }
  } finally {
    access.readOnly = false;
  }
});
