// @vitest-environment jsdom
// The Reminders page drawn and pressed: an order added and looked for, one listed already named, notes
// typed in their line, a line deleted and several at once, whether each order is printed and where, its
// items folded under **Details**, what its date and **Open** open, the lines sorted by each head, an order gone from its date looked for as the page opens, answers that overlap, and read-only. The back
// end is faked; nothing is written.
//
// Run in `app/`: `npm test`.

import { afterEach, beforeEach, test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

import { answerQuestions } from "./answers.mjs";
import { useBackend } from "./backend.mjs";

const { default: RemindersScreen } = await import("../src/lib/RemindersScreen.svelte");
const { default: PlanReminders } = await import("../src/lib/PlanReminders.svelte");
const { access } = await import("../src/lib/readOnly.svelte.ts");
const { texts } = await import("../src/texts.ts");

const words = texts.reminders;
const ONE = "580000000000000001";
const TWO = "JY0000001234";
const NOT_FOUND = { kind: "not_found" };

const MADE = "2026-10-06T14:26:00+07:00";
const line = (order_id, notes, place = NOT_FOUND, create_time = MADE, until = "2026-10-13") => ({
  order_id,
  create_time,
  until,
  notes,
  place,
});
const found = (extra = {}) => ({
  kind: "found",
  day: "2026-10-07",
  order: {
    day: "2026-10-07",
    batch_time: "10:05",
    group: "3-A",
    group_name: "Sepatu",
    file: "3-A Sepatu x88.pdf",
    first_page: 5,
    last_page: 6,
    archived: false,
    opens_input: false,
    stored_input: "3 Input 01 0123456789ab.pdf",
    input_first_page: 12,
    order_id: ONE,
    other_order_ids: [],
    account: "Toko A",
    shop: "Toko Contoh",
    courier: "J&T Express",
    tracking_id: TWO,
    items: [
      { name: "Sepatu Anak", variant: "Hitam", quantity: 1, sku: "SEP-01" },
      { name: "Kaos Kaki", variant: "", quantity: 2, sku: null },
    ],
    ship_by: "2026-10-08",
    total_quantity: 3,
    input: "labels.pdf",
    printed: true,
    ...extra,
  },
});

// The page over a faked shell: what it called there, and the back end's calls.
function draw(commands) {
  const pressed = [];
  const note = (name) => (...args) => void pressed.push([name, ...args]);
  const calls = useBackend(commands);
  render(RemindersScreen, {
    shell: {
      refreshOverview: note("day"),
      batch: { refreshPlan: note("plan") },
      openDate: note("date"),
      today: "2026-10-09",
      outputs: { view: note("view") },
    },
  });
  return { pressed, calls };
}

const type = (label, value, at = 0) => fireEvent.input(screen.getAllByLabelText(label)[at], { target: { value } });
const enter = (label, at = 0) => fireEvent.keyDown(screen.getAllByLabelText(label)[at], { key: "Enter" });
const press = (name) => fireEvent.click(screen.getByRole("button", { name }));
const said = (element) => element?.textContent.replace(/\s+/g, " ").trim() ?? "";
const list = () => [...document.querySelectorAll(".reminder")];
// Each line's Order ID, where and when its label is, and its notes.
const rows = () =>
  list().map((one) => [
    said(one.querySelector(".order")),
    ["label", "page", "found"].map((part) => said(one.querySelector(`.${part}`))).join(" ").trim(),
    one.querySelector("textarea")?.value ?? said(one.querySelector(".notes")),
  ]);
const FOUND_AT = "3-A Sepatu Pages 5–6 Wed 7 Oct 10:05";

let asked;
beforeEach(() => {
  asked = answerQuestions(() => true);
});
afterEach(() => {
  access.readOnly = false;
});

test("an order added stands in the list at once, its place empty until it is looked for", async () => {
  let looked;
  const { pressed, calls } = draw({
    reminders_list: () => [],
    reminder_add: ({ orderId, notes }) => [line(orderId, notes)],
    reminders_look: () => new Promise((resolve) => (looked = resolve)),
  });
  await screen.findByText(words.none);
  screen.getByText(words.looksFor);
  assert.ok(screen.getByRole("button", { name: words.add }).disabled, "no Order ID yet");
  await enter(words.orderId);
  assert.equal(calls.length, 1, "Enter in an empty box adds nothing");

  await type(words.orderId, ` ${ONE} `);
  await type(words.notes, "Black,\r\n not pink.");
  await enter(words.notes);
  await waitFor(() => assert.ok(looked));
  assert.deepEqual(calls[1].args, { orderId: ONE, notes: "Black, not pink." }, "a line break is a space");
  assert.deepEqual(rows(), [[ONE, "", "Black, not pink."]], "nothing said of its place yet");
  assert.equal(screen.getByLabelText(words.orderId).value, "", "the boxes are ready for the next one");
  assert.deepEqual(pressed, [["day"], ["plan"]], "the screens under the page follow");

  looked([line(ONE, "Black, not pink.", found())]);
  await screen.findByText("3-A");
  assert.deepEqual(calls[2], { command: "reminders_look", args: { orderIds: [ONE] } });
  assert.deepEqual(rows(), [[ONE, FOUND_AT, "Black, not pink."]]);
});

test("an order listed already gets the cursor in its notes, and what was typed stays", async () => {
  const { calls } = draw({ reminders_list: () => [line(TWO, "Check."), line(ONE, "")] });
  await screen.findByText(TWO);
  await type(words.orderId, TWO.toLowerCase());
  await type(words.notes, "Blue.");
  const its = list()[0].querySelector("textarea");
  for (const time of ["once", "again"]) {
    await press(words.add);
    screen.getByText(words.listed(TWO));
    assert.equal(document.activeElement, its, time);
    its.blur();
  }
  assert.equal(calls.length, 1, "nothing is written");
  assert.deepEqual(
    [screen.getByLabelText(words.orderId).value, screen.getAllByLabelText(words.notes)[0].value],
    [TWO.toLowerCase(), "Blue."],
  );
  await type(words.orderId, "");
  assert.equal(screen.queryByText(words.listed(TWO)), null, "gone with the Order ID");
});

test("a refused add puts the words back and says why", async () => {
  draw({
    reminders_list: () => [],
    reminder_add: () => Promise.reject(`${ONE} is already in the list.`),
  });
  await screen.findByText(words.none);
  await type(words.orderId, ONE);
  await type(words.notes, "Black.");
  await press(words.add);
  await screen.findByText(`${ONE} is already in the list.`);
  assert.equal(screen.getByLabelText(words.orderId).value, ONE);
  assert.equal(screen.getByLabelText(words.notes).value, "Black.");
});

test("notes are typed in their line: saved on leaving it, put back by Escape, kept when refused", async () => {
  let refuse = true;
  const { calls, pressed } = draw({
    reminders_list: () => [line(ONE, "Black.")],
    reminder_set_notes: ({ orderId, notes }) => {
      if (refuse) throw `The notes were not saved: ${orderId} is no longer in the list.`;
      return [line(orderId, notes)];
    },
  });
  await screen.findByText(ONE);
  const box = list()[0].querySelector("textarea");
  box.focus();
  await fireEvent.input(box, { target: { value: "Pink." } });
  await fireEvent.keyDown(box, { key: "Escape" });
  assert.equal(box.value, "Black.");
  box.focus();
  await fireEvent.input(box, { target: { value: "Black. " } });
  await fireEvent.blur(box);
  assert.equal(calls.length, 1, "the same notes are not written");

  box.focus();
  await fireEvent.input(box, { target: { value: "Black. Two." } });
  await fireEvent.keyDown(box, { key: "Enter" });
  await screen.findByText(`The notes were not saved: ${ONE} is no longer in the list.`);
  assert.equal(box.value, "Black. Two.", "what was typed stays");
  assert.deepEqual(pressed, []);

  refuse = false;
  box.focus();
  box.blur();
  await waitFor(() => assert.deepEqual(pressed, [["day"], ["plan"]]));
  assert.deepEqual(calls[2], { command: "reminder_set_notes", args: { orderId: ONE, notes: "Black. Two." } });
  assert.equal(screen.queryByText(/is no longer in the list/), null);
});

test("notes being typed stay when another line's answer comes", async () => {
  let answer;
  draw({
    reminders_list: () => [line(TWO, "", { kind: "not_there" }), line(ONE, "Black.")],
    reminders_look: () => new Promise((resolve) => (answer = resolve)),
  });
  await waitFor(() => assert.ok(answer));
  const box = list().find((one) => one.textContent.includes(ONE)).querySelector("textarea");
  box.focus();
  await fireEvent.input(box, { target: { value: "Black, large" } });
  answer([line(TWO, "", found()), line(ONE, "Black.")]);
  await screen.findByText("3-A");
  assert.equal(box.value, "Black, large");
});

test("Delete asks once, then the line is gone", async () => {
  let yes = false;
  asked = answerQuestions(() => yes);
  const { calls } = draw({ reminders_list: () => [line(ONE, "Black.")], reminder_delete: () => [] });
  await screen.findByText(ONE);
  await press(words.deleteOne(ONE));
  assert.deepEqual(asked, [words.askDelete(ONE)]);
  assert.equal(calls.length, 1, "Cancel deletes nothing");
  yes = true;
  await press(words.deleteOne(ONE));
  await screen.findByText(words.none);
  assert.deepEqual(calls[1], { command: "reminder_delete", args: { orderIds: [ONE] } });
});

test("the date opens that date and Open its PDF, the input PDF when the group PDF is gone", async () => {
  const place = [found(), found({ opens_input: true }), found({ archived: true }), { ...found(), order: null }];
  const { pressed } = draw({ reminders_list: () => place.map((one, at) => line(`${ONE}${at}`, "", one)) });
  await screen.findByText(`${ONE}0`);
  await fireEvent.click(screen.getAllByTitle(words.openDate)[3]);
  const shown = screen.getAllByRole("button", { name: texts.search.open });
  const opens = shown.filter((button) => !button.disabled);
  assert.equal(shown.length, 3, "none on a line whose files do not read");
  assert.equal(opens.length, 2, "greyed on a date with no PDF");
  assert.equal(shown[2].title, texts.day.deleted, "which says why");
  assert.equal(opens[1].title, texts.search.openInput, "as Search says it");
  await fireEvent.click(opens[0]);
  await fireEvent.click(opens[1]);
  assert.deepEqual(pressed, [
    ["date", "2026-10-07"],
    ["view", "2026-10-07", "3-A Sepatu x88.pdf", 5],
    ["view", "2026-10-07", "3 Input 01 0123456789ab.pdf", 12],
  ]);
  assert.equal(rows()[2][1], FOUND_AT, "the page is still said once its PDF is deleted");
  assert.equal(said(list()[2].querySelector(".tools")), `${texts.search.open} ${words.delete} ${words.details}`);
  assert.equal(said(list()[3].querySelector(".tools")), words.delete);
  assert.equal(rows()[3][1], "Wed 7 Oct", "no time when its files do not read");
});

test("each head sorts the lines, and turns them around when it is pressed again", async () => {
  const on = (day, group, page) => ({ ...found({ group, first_page: page }), day });
  draw({
    reminders_list: () => [
      line("580000000000000003", "", on("2026-10-06", "10-A", 1), "2026-10-05T09:00:00+07:00"),
      line("580000000000000001", "", on("2026-10-07", "2-A", 30), "2026-10-07T07:00:00+07:00"),
      line("jy0000001234", "", NOT_FOUND, null),
      line("580000000000000002", "", on("2026-10-07", "2-A", 4), "2026-10-06T23:59:00+07:00"),
      line("JY0000001233", "", NOT_FOUND, "2026-10-07T06:59:00+07:00"),
    ],
  });
  await screen.findByText("jy0000001234");
  const order = () => rows().map(([id]) => id.slice(-4));
  screen.getByText(words.count(5, 0, 2, 0));
  assert.deepEqual(order(), ["1233", "1234", "0002", "0001", "0003"], "not found first, then the newest date");
  const head = (label) => screen.getByRole("button", { name: label });
  await fireEvent.click(head(words.label));
  assert.deepEqual(order(), ["0003", "0002", "0001", "1233", "1234"], "one date's by page both ways");
  assert.deepEqual(
    [words.orderHead, words.label, words.notes].map((label) => head(label).title),
    [words.sortByOrder, words.sortByLabel, words.sortByAdded],
  );
  await fireEvent.click(head(words.notes));
  assert.deepEqual(order(), ["1234", "0003", "0002", "1233", "0001"], "the oldest first");
  await fireEvent.click(head(words.notes));
  assert.deepEqual(order(), ["0001", "1233", "0002", "0003", "1234"]);
  await fireEvent.click(head(words.orderHead));
  assert.deepEqual(order(), ["0001", "0002", "0003", "1233", "1234"]);
  assert.equal(said(list()[0].querySelector(".made")), "Wed 7 Oct 07:00");
  assert.equal(list()[4].querySelector(".made"), null, "made by a version that kept no time");
});

test("found and not printed stands first; one past its last date says it is not looked for", async () => {
  draw({
    reminders_list: () => [
      line("580000000000000001", "", found()),
      line("580000000000000002", "", NOT_FOUND, "2026-10-01T09:00:00+07:00", "2026-10-08"),
      line("580000000000000003", "", NOT_FOUND, MADE, "2026-10-09"),
      line("580000000000000004", "", found({ printed: false })),
    ],
  });
  await screen.findByText("580000000000000004");
  assert.deepEqual(
    rows().map(([id]) => id.slice(-1)),
    ["4", "3", "2", "1"],
  );
  screen.getByText(words.count(4, 1, 1, 1));
  const state = list().map((one) =>
    ["state", "looked", "until"].map((part) => said(one.querySelector(`.${part}`))).join(" ").trim(),
  );
  assert.deepEqual(state, [
    words.notPrinted,
    `${words.notFound} ${words.lookingUntil} Fri 9 Oct`,
    `${words.notFound} ${words.stopped} Thu 8 Oct`,
    words.printed,
  ]);
});

test("a found order says what Search says of it, its items folded until opened", async () => {
  draw({ reminders_list: () => [line(ONE, "", found())] });
  await screen.findByText(ONE);
  assert.equal(said(list()[0].querySelector(".about")), `Toko Contoh ${ONE} J&T Express ${TWO}`);
  assert.equal(screen.queryByText("Sepatu Anak"), null);
  const fold = screen.getByRole("button", { name: words.details });
  await fireEvent.click(fold);
  screen.getByText("Sepatu Anak");
  screen.getByText("SEP-01");
  screen.getByText(texts.search.total);
  const { item, variant, sku } = texts.summary.columns;
  for (const head of [item, variant, sku]) screen.getByText(head);
  await fireEvent.click(fold);
  assert.equal(screen.queryByText("Sepatu Anak"), null);
});

test("lines ticked are deleted together, asked once; Shift ticks the ones between", async () => {
  const ids = ["580000000000000001", "580000000000000002", "580000000000000003"];
  const { calls } = draw({
    reminders_list: () => ids.map((id) => line(id, "")),
    reminder_delete: () => [],
  });
  await screen.findByText(ids[0]);
  const tick = (id, shiftKey = false) =>
    fireEvent.click(screen.getByRole("checkbox", { name: words.tickOne(id) }), { shiftKey });
  const all = screen.getByRole("checkbox", { name: words.tickAll });
  await tick(ids[0]);
  screen.getByText(words.selected(1));
  assert.ok(all.indeterminate);
  await tick(ids[2], true);
  screen.getByText(words.selected(3));
  assert.ok(all.checked);
  await fireEvent.click(all);
  assert.equal(screen.queryByText(words.selected(3)), null);
  await tick(ids[0]);
  await tick(ids[1]);
  await press(words.delete);
  await screen.findByText(words.none);
  assert.deepEqual(asked, [words.askDeleteMany(2)]);
  assert.deepEqual(calls[1], { command: "reminder_delete", args: { orderIds: [ids[0], ids[1]] } });
});

test("an order gone from its date is looked for as the page opens", async () => {
  const { calls } = draw({
    reminders_list: () => [line(TWO, ""), line(ONE, "", { kind: "not_there" })],
    reminders_look: () => [line(TWO, ""), line(ONE, "")],
  });
  await waitFor(() => assert.equal(screen.getAllByText(words.notFound).length, 2));
  assert.deepEqual(calls[1].args, { orderIds: [ONE] });
});

test("answers that overlap end in the lines as they are", async () => {
  const answers = [];
  const held = () => new Promise((resolve, reject) => answers.push({ resolve, reject }));
  let lists = 0;
  draw({
    reminders_list: () => [[], [line(TWO, ""), line(ONE, "")]][lists++],
    reminder_add: ({ orderId }) => [line(orderId, "")],
    reminders_look: held,
  });
  await screen.findByText(words.none);
  for (const id of [ONE, TWO]) {
    await type(words.orderId, id);
    await press(words.add);
    await waitFor(() => assert.equal(answers.length, id === ONE ? 1 : 2));
  }
  answers[1].resolve([line(ONE, ""), line(TWO, "")]);
  answers[0].reject("The disk is gone.");
  await screen.findByText("The disk is gone.");
  await waitFor(() => assert.equal(rows().length, 2, "read again once both ended"));
  assert.equal(lists, 2);
});

test("read-only shows the list and offers no change", async () => {
  access.readOnly = true;
  draw({ reminders_list: () => [line(ONE, "Black.", found())] });
  await screen.findByText(ONE);
  for (const name of [words.add, words.deleteOne(ONE)]) assert.equal(screen.queryByRole("button", { name }), null);
  screen.getByRole("button", { name: texts.search.open });
  assert.equal(screen.queryByRole("checkbox"), null);
  screen.getByText(words.looksFor);
  assert.equal(document.querySelector("textarea"), null);
  assert.deepEqual(rows(), [[ONE, FOUND_AT, "Black."]]);
});

test("a list that does not read says why", async () => {
  draw({ reminders_list: () => Promise.reject("app.toml, line 2: it is broken") });
  await screen.findByText("app.toml, line 2: it is broken");
  assert.equal(list().length, 0);
});

test("the Sort screen's card names each order, its group and its notes, and is not there without one", () => {
  const { unmount } = render(PlanReminders, { reminders: [] });
  assert.equal(screen.queryByText(words.title), null);
  unmount();
  render(PlanReminders, { reminders: [{ order_id: ONE, group: "3-A", notes: "Black." }] });
  screen.getByText(words.title);
  assert.equal(screen.getByRole("listitem").textContent.replace(/\s+/g, " ").trim(), `${ONE} 3-A Black.`);
});

test("a label with no sender, courier or tracking ID says what stands in their places", async () => {
  draw({ reminders_list: () => [line(ONE, "", found({ shop: null, courier: null, tracking_id: null }))] });
  await screen.findByText(ONE);
  assert.equal(
    said(list()[0].querySelector(".about")),
    `Toko A ${ONE} ${words.noCourier} ${texts.search.noTracking}`,
  );
});
