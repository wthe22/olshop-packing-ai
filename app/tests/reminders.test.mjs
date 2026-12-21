// @vitest-environment jsdom
// The Reminders page drawn and pressed: an order added and looked for, one listed already opened in its
// place, a line edited, refused and deleted, where each order is and what its date and page open, an
// order gone from its date looked for as the page opens, answers that overlap, and read-only. The back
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

const line = (order_id, notes, place = NOT_FOUND) => ({ order_id, notes, place });
const found = (extra = {}) => ({
  kind: "found",
  day: "2026-10-07",
  at: {
    day: "2026-10-07",
    group: "3-A",
    file: "3-A Sepatu x88.pdf",
    first_page: 5,
    last_page: 6,
    archived: false,
    opens_input: false,
    stored_input: "3 Input 01 0123456789ab.pdf",
    input_first_page: 12,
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
      refreshPlan: note("plan"),
      openDate: note("date"),
      outputs: { view: note("view") },
    },
  });
  return { pressed, calls };
}

const type = (label, value, at = 0) => fireEvent.input(screen.getAllByLabelText(label)[at], { target: { value } });
const enter = (label, at = 0) => fireEvent.keyDown(screen.getAllByLabelText(label)[at], { key: "Enter" });
const press = (name) => fireEvent.click(screen.getByRole("button", { name }));
// Each line's cells but its buttons'.
const rows = () =>
  screen
    .getAllByRole("row")
    .slice(1)
    .map((row) => [...row.cells].slice(0, 3).map((cell) => cell.textContent.replace(/\s+/g, " ").trim()));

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
  await screen.findByText(words.found);
  assert.deepEqual(calls[2], { command: "reminders_look", args: { orderIds: [ONE] } });
  assert.deepEqual(rows(), [[ONE, "Found Wed, 7 Oct 3-A p. 5–6", "Black, not pink."]]);
});

test("an order listed already opens its line, and what was typed stays", async () => {
  const { calls } = draw({ reminders_list: () => [line(TWO, "Check."), line(ONE, "")] });
  await screen.findByText(TWO);
  await type(words.orderId, TWO.toLowerCase());
  await type(words.notes, "Blue.");
  await press(words.add);
  assert.equal(calls.length, 1, "nothing is written");
  screen.getByText(words.listed(TWO));
  const [adding, editing] = screen.getAllByLabelText(words.orderId);
  const [added, edited] = screen.getAllByLabelText(words.notes);
  assert.deepEqual([adding.value, added.value], [TWO.toLowerCase(), "Blue."]);
  assert.deepEqual([editing.value, edited.value], [TWO, "Check."]);
  assert.equal(document.activeElement, edited, "ready to add to its notes");
  await press(words.cancel);
  assert.equal(screen.queryByText(words.listed(TWO)), null, "gone with the opened line");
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

test("a line is edited in its place: saved, looked for with another Order ID, or refused", async () => {
  let refuse = true;
  const { calls, pressed } = draw({
    reminders_list: () => [line(ONE, "Black.")],
    reminder_edit: ({ orderId, notes }) => {
      if (refuse) throw `${orderId} is already in the list.`;
      return [line(orderId.trim(), notes)];
    },
    reminders_look: ({ orderIds }) => [line(orderIds[0], "Black. Two.", found())],
  });
  await screen.findByText(ONE);
  await press(words.edit);
  await fireEvent.keyDown(screen.getAllByLabelText(words.notes)[1], { key: "Escape" });
  assert.equal(screen.getAllByLabelText(words.notes).length, 1, "Escape leaves the line as it was");

  await press(words.edit);
  await type(words.orderId, "", 1);
  assert.ok(screen.getByRole("button", { name: words.save }).disabled);
  await enter(words.orderId, 1);
  await type(words.orderId, TWO, 1);
  await type(words.notes, "Black. Two.", 1);
  await enter(words.orderId, 1);
  await screen.findByText(`${TWO} is already in the list.`);
  assert.equal(screen.getAllByLabelText(words.notes)[1].value, "Black. Two.", "what was typed stays");

  refuse = false;
  await press(words.save);
  await screen.findByText(words.found);
  assert.deepEqual(
    calls.slice(2).map((call) => call.args),
    [{ was: ONE, orderId: TWO, notes: "Black. Two." }, { orderIds: [TWO] }],
  );
  assert.deepEqual(pressed, [["day"], ["plan"]]);
});

test("× asks once, then the line is gone", async () => {
  let yes = false;
  asked = answerQuestions(() => yes);
  const { calls } = draw({ reminders_list: () => [line(ONE, "Black.")], reminder_delete: () => [] });
  await screen.findByText(ONE);
  await press(words.delete(ONE));
  assert.deepEqual(asked, [words.askDelete(ONE)]);
  assert.equal(calls.length, 1, "Cancel deletes nothing");
  yes = true;
  await press(words.delete(ONE));
  await screen.findByText(words.none);
  assert.deepEqual(calls[1], { command: "reminder_delete", args: { orderId: ONE } });
});

test("the date opens that date and the page its PDF, the input PDF when the group PDF is gone", async () => {
  const place = [found(), found({ opens_input: true }), found({ archived: true }), { ...found(), at: null }];
  const { pressed } = draw({ reminders_list: () => place.map((one, at) => line(`${ONE}${at}`, "", one)) });
  await screen.findByText(`${ONE}0`);
  await fireEvent.click(screen.getAllByText("Wed, 7 Oct")[3]);
  const pages = screen.getAllByText("p. 5–6");
  assert.equal(pages.length, 2, "no page to open on a date with no PDF, or whose files do not read");
  await fireEvent.click(pages[0]);
  await fireEvent.click(pages[1]);
  assert.deepEqual(pressed, [
    ["date", "2026-10-07"],
    ["view", "2026-10-07", "3-A Sepatu x88.pdf", 5],
    ["view", "2026-10-07", "3 Input 01 0123456789ab.pdf", 12],
  ]);
  screen.getByText(texts.day.deleted);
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
  assert.equal(screen.queryByRole("button", { name: words.add }), null);
  assert.deepEqual(rows(), [[ONE, "Found Wed, 7 Oct 3-A p. 5–6", "Black."]]);
});

test("a list that does not read says why", async () => {
  draw({ reminders_list: () => Promise.reject("app.toml, line 2: it is broken") });
  await screen.findByText("app.toml, line 2: it is broken");
  assert.equal(screen.queryByRole("table"), null);
});

test("the Sort screen's card names each order, its group and its notes, and is not there without one", () => {
  const { unmount } = render(PlanReminders, { reminders: [] });
  assert.equal(screen.queryByText(words.title), null);
  unmount();
  render(PlanReminders, { reminders: [{ order_id: ONE, group: "3-A", notes: "Black." }] });
  screen.getByText(words.title);
  assert.equal(screen.getByRole("listitem").textContent.replace(/\s+/g, " ").trim(), `${ONE} 3-A Black.`);
});
