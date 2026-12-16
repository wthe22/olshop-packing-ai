// @vitest-environment jsdom
// The Parse rules page drawn and pressed: each courier with its clues, its form with **Change** and
// **Add**, its logos forgotten and **Delete** greyed while a sort rule picks it; the images that are
// not couriers forgotten; a list written whole; read-only mode. The back end is faked; nothing is
// written.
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

const courier = (code, name, more = {}) => ({
  code,
  name,
  tracking_id: null,
  tracking_caption: null,
  text: [],
  logos: 0,
  picked_by: null,
  ...more,
});

function rules() {
  return {
    couriers: [
      courier("jnt", "J&T Express", { tracking_id: "J[XY]\\d{10}", text: ["jet.co.id"], logos: 1 }),
      courier("gojek", "Gojek", {
        tracking_id: "[A-Z]{2}\\d{4}",
        tracking_caption: "Kode Pengambilan",
        text: ["GKS"],
        picked_by: "harian",
      }),
      courier("kilat", "Kurir Kilat"),
    ],
    not_couriers: 5,
    order_id_forms: ["5\\d{17}"],
    order_id_captioned: [{ caption: "No. Pesanan", form: "\\d{6}[0-9A-Z]{8}" }],
    ship_by: ["In transit by", "Batas Kirim"],
    packing_list: ["Packing List"],
  };
}

// A fake back end that keeps the rules each write makes.
function backend() {
  let now = rules();
  const set = (code, change) => {
    now = { ...now, couriers: now.couriers.map((c) => (c.code === code ? { ...c, ...change } : c)) };
    return now.couriers;
  };
  const calls = useBackend({
    parse_rules: () => now,
    courier_change: ({ code, edit }) => set(code, edit),
    courier_add: ({ edit }) => {
      now = { ...now, couriers: [...now.couriers, courier("jne", edit.name, edit)] };
      return now.couriers;
    },
    courier_forget_logos: ({ code }) => {
      set(code, { logos: 0 });
      return now;
    },
    courier_delete: ({ code }) => {
      now = { ...now, couriers: now.couriers.filter((c) => c.code !== code) };
      return now;
    },
    not_couriers_forget: () => (now = { ...now, not_couriers: 0 }),
    parse_list_write: ({ edit }) => {
      if (edit.entries.length === 0) throw "Keep at least one.";
      if (edit.kind === "ship_by") now = { ...now, ship_by: edit.entries };
      return now;
    },
  });
  return calls;
}

const row = (name) => screen.getByText(name).closest(".row");
const sent = (calls, command) => calls.filter((call) => call.command === command).map((call) => call.args);

test("each courier shows its clues; Change sends its caption and words, Add makes one, Esc closes the form only", async () => {
  const calls = backend();
  render(ParseRulesScreen);
  await screen.findByText("J&T Express");
  assert.ok(screen.getByText("J[XY]\\d{10}"));
  assert.ok(screen.getByText(`· ${t.readAfter("Kode Pengambilan")}`));
  assert.ok(screen.getByText(`· ${t.prints(["GKS"])}`));
  assert.ok(screen.getByText(`· ${t.logos(1)}`));
  assert.ok(screen.getByText(t.noForm));

  await fireEvent.click(within(row("Kurir Kilat")).getByRole("button", { name: t.change }));
  await fireEvent.keyDown(window, { key: "Escape" });
  assert.equal(screen.queryByRole("dialog"), null);

  await fireEvent.click(within(row("Gojek")).getByRole("button", { name: t.change }));
  const dialog = screen.getByRole("dialog", { name: cw.changeTitle("Gojek") });
  const [name, form, caption, word] = within(dialog).getAllByRole("textbox");
  assert.equal(name.value, "Gojek");
  assert.equal(caption.value, "Kode Pengambilan");
  assert.equal(word.value, "GKS");
  await fireEvent.click(within(dialog).getByRole("button", { name: t.addEntry }));
  await fireEvent.input(within(dialog).getAllByRole("textbox")[4], { target: { value: "GoSend" } });
  await fireEvent.input(caption, { target: { value: "" } });
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await waitFor(() => assert.equal(screen.queryByRole("dialog"), null));
  assert.equal(form.value, "[A-Z]{2}\\d{4}");
  assert.deepEqual(sent(calls, "courier_change"), [
    {
      code: "gojek",
      edit: { name: "Gojek", tracking_id: "[A-Z]{2}\\d{4}", tracking_caption: null, text: ["GKS", "GoSend"] },
    },
  ]);

  await fireEvent.click(screen.getByRole("button", { name: t.add }));
  const added = screen.getByRole("dialog", { name: cw.newTitle });
  await fireEvent.input(within(added).getAllByRole("textbox")[0], { target: { value: "JNE" } });
  await fireEvent.click(within(added).getByRole("button", { name: cw.save }));
  await screen.findByText("JNE");
  assert.deepEqual(sent(calls, "courier_add")[0].edit, {
    name: "JNE",
    tracking_id: null,
    tracking_caption: null,
    text: [],
  });
});

test("Forget asks first and keeps the form open; Delete is grey while a sort rule picks the courier", async () => {
  const calls = backend();
  const asked = answerQuestions(() => true);
  render(ParseRulesScreen);
  await fireEvent.click(within(await screen.findByText("J&T Express").then(() => row("J&T Express"))).getByRole("button", { name: t.change }));
  let dialog = screen.getByRole("dialog");
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.forget }));
  await waitFor(() => assert.equal(within(dialog).queryByRole("button", { name: cw.forget }), null));
  assert.deepEqual(asked[0], cw.askForget("J&T Express", 1));
  assert.deepEqual(sent(calls, "courier_forget_logos"), [{ code: "jnt" }]);
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.delete }));
  await waitFor(() => assert.equal(screen.queryByRole("dialog"), null));
  assert.equal(screen.queryByText("J&T Express"), null);

  await fireEvent.click(within(row("Gojek")).getByRole("button", { name: t.change }));
  dialog = screen.getByRole("dialog");
  const remove = within(dialog).getByRole("button", { name: cw.delete });
  assert.equal(remove.disabled, true);
  assert.equal(remove.title, cw.picked("harian"));
  await fireEvent.keyDown(window, { key: "Escape" });

  await fireEvent.click(within(row(t.notCouriers(5))).getByRole("button", { name: t.forget }));
  await waitFor(() => assert.equal(screen.queryByText(t.notCouriers(5)), null));
  assert.deepEqual(asked[2], t.askForgetNot(5));
});

test("a list form writes the list whole and shows a refusal in place", async () => {
  const calls = backend();
  render(ParseRulesScreen);
  await screen.findByText("In transit by · Batas Kirim");
  await fireEvent.click(within(row(t.readAfterRow)).getByRole("button", { name: t.change }));
  const dialog = screen.getByRole("dialog", { name: t.lists.ship_by.title });
  const removes = within(dialog).getAllByRole("button", { name: t.remove });
  await fireEvent.click(removes[0]);
  await fireEvent.click(within(dialog).getByRole("button", { name: cw.save }));
  await screen.findByText("Batas Kirim");
  assert.deepEqual(sent(calls, "parse_list_write"), [{ edit: { kind: "ship_by", entries: ["Batas Kirim"] } }]);

  await fireEvent.click(within(row(t.pagesThatPrint)).getByRole("button", { name: t.change }));
  const packing = screen.getByRole("dialog", { name: t.lists.packing_list.title });
  await fireEvent.click(within(packing).getByRole("button", { name: t.remove }));
  await fireEvent.click(within(packing).getByRole("button", { name: cw.save }));
  await within(packing).findByText("Keep at least one.");

  await fireEvent.keyDown(window, { key: "Escape" });
  await fireEvent.click(within(row(t.anywhere)).getByRole("button", { name: t.change }));
  const forms = screen.getByRole("dialog", { name: t.lists.order_id_forms.title });
  await fireEvent.input(within(forms).getByRole("textbox"), { target: { value: "5\\d{17" } });
  assert.ok(within(forms).getByText(t.notRegex));
  assert.equal(within(forms).getByRole("button", { name: cw.save }).disabled, true);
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
