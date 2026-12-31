// @vitest-environment jsdom
// The Reprint screen drawn and pressed: a group PDF picked, its pages typed, a chip each, the print
// preview of them all, the chips taken off one by one, and what is asked while one is left; a page found by
// its label and looked at. The back end and the print preview are faked.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { useBackend } from "./backend.mjs";
import { answerQuestions } from "./answers.mjs";
import { batchView, dayOverview, groupPdf } from "./fixtures.ts";
import { Shell, backend } from "./shellKit.mjs";

const { default: ReprintScreen } = await import("../src/lib/ReprintScreen.svelte");
const { texts } = await import("../src/texts.ts");
const { access } = await import("../src/lib/readOnly.svelte.ts");

const DAY = "2026-10-07";
const BYTES = new Uint8Array([37, 80, 68, 70]).buffer;
const words = texts.reprint;

const pdf = (batch, group, name, problem = null, pages = 35) =>
  groupPdf(group, { name, file: `${batch}-${group} ${name} x34.pdf`, pages, problem });
const overview = dayOverview(
  [
    batchView(2, { pdfs: [pdf(2, "A", "Sepatu"), pdf(2, "B", "Spion", "gone", 402)] }),
    batchView(1, { pdfs: [pdf(1, "A", "Sepatu", "missing"), pdf(1, "B", "Spion", "deleted")] }),
  ],
  { day: DAY },
);

// Its orders: one a page, but the third, which fills pages 3 and 4 and printed no tracking ID.
const order = (first_page, last_page, order_id, tracking_id) => ({ order_id, tracking_id, first_page, last_page });
const orders = [
  order(1, 1, "580000000000000001", "JY0000001234"),
  order(2, 2, "580000000000000002", "JY0000005678"),
  order(3, 4, "580000000000001234", null),
  order(5, 5, "2610030000EFGH", "JY 0000 0099 99"),
];

// The screen open on the date, a past one with **Read only** off unless `locked`; every command the back end
// was asked, but the ones that only listen.
function opened(extra = {}, today = "2026-10-08", locked = false) {
  access.edited = locked ? null : DAY;
  const calls = useBackend({
    ...backend(),
    day_overview: () => overview,
    print_output: () => ({ kind: "opened" }),
    reprint_orders: () => orders,
    reprint_page: ({ file, page }) => `data:${file} ${page}`,
    reprint_pdf: () => BYTES,
    output_pdf: () => BYTES,
    ...extra,
  });
  const shell = new Shell();
  shell.day = DAY;
  shell.today = today;
  shell.overview = overview;
  shell.navigate("reprint");
  const previews = [];
  shell.outputs.preview = async (bytes) => previews.push(bytes);
  render(ReprintScreen, { props: { shell } });
  return { shell, calls, previews };
}

const button = (name) => screen.getByRole("button", { name });
// A PDF of the list, by its name; its pages follow it.
const listed = (name) => button(new RegExp(`^${name}`));
const box = () => screen.getByLabelText(words.pages);
const finder = () => screen.getByLabelText(words.find);
const find = (value) => fireEvent.input(finder(), { target: { value } });
const number = () => screen.getByLabelText(words.page);
const picture = () => document.querySelector(".page img")?.getAttribute("src") ?? null;
const shows = (page, file = "2-A Sepatu x34.pdf") =>
  waitFor(() => assert.deepEqual([number().value, picture()], [`${page}`, `data:${file} ${page}`]));
const chips = () => screen.queryAllByRole("listitem").map((chip) => chip.textContent.trim());
// The chip of the page shown, marked.
const marked = () => screen.queryAllByRole("button", { current: true }).filter((one) => one.closest("li")).map((one) => one.textContent);
const type = (value) => fireEvent.input(box(), { target: { value } });
const add = async (value) => {
  await type(value);
  await fireEvent.click(button(words.add));
};
// **Print**, off for as long as the PDF picked or printed is made ready.
const print = async () => {
  await waitFor(() => assert.equal(button(words.print).disabled, false));
  await fireEvent.click(button(words.print));
};
const reprints = (calls) => calls.filter(({ command }) => command === "reprint_pdf").map(({ args }) => args);

test("the date's PDFs that can be printed are listed by batch, and one is picked", async () => {
  opened();
  assert.deepEqual(
    screen.getAllByRole("button", { name: /^\d-/ }).map((item) => item.textContent),
    ["2-A Sepatu 35 —", "2-B Spion 402 —"],
    "each with its pages and its mark",
  );
  assert.ok(screen.getByText("Batch 2"));
  assert.ok(screen.getByText(words.pagesHead));
  assert.equal(screen.queryByText("Batch 1"), null, "none of its PDFs is there");
  assert.ok(screen.getByText(words.pick));

  await fireEvent.click(listed("2-A Sepatu"));
  const titles = screen.getAllByRole("heading", { level: 3 }).map((title) => title.textContent);
  assert.deepEqual(titles, [words.search, words.toReprint]);
  assert.equal(document.activeElement, finder());
  assert.ok(button(words.add).disabled);
  assert.equal(screen.queryByRole("button", { name: words.print }), null, "nothing to print");
});

test("each PDF of the list says whether it is marked printed, only sent, or neither", () => {
  const [first, second] = overview.batches[0].pdfs;
  const pdfs = [
    { ...first, printed: true, sent: "09:14" },
    { ...second, sent: "10:42" },
    { ...second, group: "C", file: "2-C Lainnya x1.pdf" },
  ];
  const marked = { ...overview, batches: [{ batch: 2, pdfs }] };
  useBackend(backend());
  const shell = new Shell();
  shell.day = DAY;
  shell.today = DAY;
  shell.overview = marked;
  render(ReprintScreen, { props: { shell } });
  assert.ok(screen.getByText(words.printedHead));
  assert.ok(screen.getByText(words.sent), "in a word, its time on hover");
  assert.deepEqual(
    screen.getAllByRole("img").map((mark) => mark.getAttribute("aria-label")),
    [words.done, words.sentAt("10:42"), words.notDone],
  );
});

test("a past date that is read only lists no PDF that would have to be made again", () => {
  opened({}, "2026-10-08", true);
  assert.deepEqual(
    screen.getAllByRole("button", { name: /^\d-/ }).map((item) => item.textContent),
    ["2-A Sepatu 35 —"],
  );
});

test("the title says how far the date is from today", () => {
  opened({}, DAY);
  assert.ok(screen.getByText("today"));
  cleanup();
  opened();
  assert.ok(screen.getByText("yesterday"));
});

test("each page or range is a chip; Print prints them all, and again after an × what is left", async () => {
  const { shell, calls, previews } = opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await add("26-27, 7, 9, 11-12");
  assert.deepEqual(chips(), ["7", "9", "11–12", "26–27"]);
  assert.equal(box().value, "");
  assert.ok(screen.getByText("6 pages"));

  await print();
  await waitFor(() => assert.deepEqual(previews, [BYTES]));
  const file = "2-A Sepatu x34.pdf";
  assert.deepEqual(reprints(calls), [{ day: DAY, file, pages: [7, 9, 11, 12, 26, 27] }]);
  assert.equal(chips().length, 4, "the owner looks at the paper first");

  for (const range of ["7", "11–12", "26–27"]) await fireEvent.click(button(words.removeLabel(range)));
  assert.deepEqual(chips(), ["9"]);
  await fireEvent.click(button(words.removeLabel("9")), { detail: 2 });
  assert.deepEqual(chips(), ["9"], "the second press of a double click takes no other chip off");
  await print();
  await waitFor(() => assert.equal(previews.length, 2));
  assert.deepEqual(reprints(calls)[1].pages, [9]);

  await fireEvent.click(button(words.removeLabel("9")));
  assert.equal(screen.queryByText(/^\d+ pages?$/), null, "no count beside the last button");
  answerQuestions(() => assert.fail("nothing is left to ask about"));
  await fireEvent.click(button(texts.nav.close));
  await waitFor(() => assert.equal(shell.overlay, null));
  const written = calls.filter(({ command }) => command.startsWith("set_"));
  assert.deepEqual(written, [], "neither Sent nor Printed changes by itself");
});

test("with the list empty the last button marks the PDF as printed, and takes it back", async () => {
  let fail = false;
  const { shell, calls } = opened({
    set_printed: () => {
      if (fail) throw "the batch is gone";
      return [];
    },
  });
  await fireEvent.click(listed("2-A Sepatu"));
  await add("7");
  assert.equal(screen.queryByRole("button", { name: texts.day.mark }), null, "a page is left");
  await fireEvent.click(button(words.removeLabel("7")));
  await type("9");
  assert.equal(screen.queryByRole("button", { name: texts.day.mark }), null, "a page typed is printed first");
  await type("");

  await fireEvent.click(button(texts.day.mark));
  await waitFor(() => assert.ok(button(texts.day.unmark)));
  await fireEvent.click(button(texts.day.unmark), { detail: 2 });
  assert.equal(listed("2-A Sepatu").textContent, "2-A Sepatu 35 ", "the tick in the list");
  assert.ok(screen.getByRole("img", { name: words.done }));
  assert.equal(shell.overview.batches[0].pdfs[0].printed, true, "and on the Day screen");

  fail = true;
  await fireEvent.click(button(texts.day.unmark));
  await waitFor(() => assert.equal(screen.getByRole("alert").textContent, "the batch is gone"));
  assert.ok(button(texts.day.unmark), "still marked");
  fail = false;
  await fireEvent.click(button(texts.day.unmark));
  await waitFor(() => assert.ok(button(texts.day.mark)));
  assert.equal(screen.queryByRole("alert"), null);
  const marks = calls.filter(({ command }) => command === "set_printed").map(({ args }) => args);
  const of = { day: DAY, batch: 2, group: "A" };
  assert.deepEqual(marks, [true, false, false].map((printed) => ({ ...of, printed })), "a double click marks once");
});

test("a past date that is read only is not marked, and says why", async () => {
  opened({}, "2026-10-08", true);
  await fireEvent.click(listed("2-A Sepatu"));
  assert.deepEqual([button(texts.day.mark).disabled, button(texts.day.mark).title], [true, words.locked]);
});

test("what is typed wrong adds nothing and prints nothing; what is still in the box is printed too", async () => {
  const { calls, previews } = opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await add("7, 41");
  assert.equal(screen.getByRole("alert").textContent, words.pastEnd(41, 35));
  assert.deepEqual([chips(), box().value], [[], "7, 41"]);
  await type("7, 4");
  assert.equal(screen.queryByRole("alert"), null, "being put right");
  await type("7, 41");
  await print();
  assert.deepEqual(reprints(calls), []);

  await add("7");
  assert.equal(screen.queryByRole("alert"), null);
  await type("14");
  assert.ok(screen.getByText(words.left(2)), "what Print prints: the box too");
  await print();
  await waitFor(() => assert.equal(previews.length, 1));
  assert.deepEqual(chips(), ["7", "14"]);
  assert.deepEqual(reprints(calls)[0].pages, [7, 14]);
});

test("leaving, or another PDF, asks while a page is left, a typed one too", async () => {
  const { shell } = opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await add("7, 9");
  await type("10");
  const asked = [];
  answerQuestions((question) => asked.push(question.title) > 2);
  await fireEvent.keyDown(window, { key: "Escape" });
  await fireEvent.click(listed("2-B Spion"));
  await fireEvent.click(listed("2-A Sepatu"));
  assert.equal(asked.length, 2, "the PDF picked already asks nothing");
  assert.deepEqual([shell.overlay, chips(), box().value], ["reprint", ["7", "9"], "10"]);
  assert.equal(asked[0], words.askDiscard(3, "2-A").title);

  await fireEvent.click(listed("2-B Spion"));
  await waitFor(() => assert.deepEqual(chips(), []));
  await fireEvent.keyDown(window, { key: "Escape" });
  await waitFor(() => assert.equal(shell.overlay, null));
  assert.equal(asked.length, 3);
});

test("a PDF not in the folder is made again first; what stops a print is said on the screen", async () => {
  const again = opened({ print_output: () => ({ kind: "written_again", after_save: [] }) });
  await fireEvent.click(listed("2-B Spion"));
  await add("3");
  await print();
  await waitFor(() => assert.equal(again.previews.length, 1));
  const asked = again.calls.map(({ command }) => command).filter((command) => !command.startsWith("plugin"));
  assert.deepEqual(asked.slice(0, 2), ["print_output", "day_overview"], "made again as it is picked");
  assert.ok(asked.lastIndexOf("print_output") < asked.indexOf("reprint_pdf"), "and before a print");
});

test("a PDF that could not be made again, or not copied, prints nothing", async () => {
  const errors = ["page 3 of labels_1.pdf is in no output."];
  let kind = "not_kept";
  const { shell, calls, previews } = opened({
    print_output: () => ({ kind, errors }),
    reprint_pdf: () => {
      throw "the pages did not pass the check";
    },
  });
  const said = (why) =>
    waitFor(() => assert.deepEqual([screen.queryByRole("alert")?.textContent, shell.writing], [why, false]));
  await fireEvent.click(listed("2-B Spion"));
  await said(texts.day.restoreFailed("2-B Spion x34.pdf", errors));
  assert.equal(calls.some(({ command }) => command === "reprint_page"), false, "no page to show");
  await add("3");
  await print();
  await said(texts.day.restoreFailed("2-B Spion x34.pdf", errors));
  assert.deepEqual(reprints(calls), []);

  kind = "opened";
  await print();
  await said("the pages did not pass the check");
  assert.deepEqual([previews, chips(), shell.error], [[], ["3"], null]);
});

test("a page is found by a part of either ID, and Enter or a press goes to the next one found", async () => {
  opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await shows(1);
  assert.ok(screen.getByText("JY0000001234"));

  await find("5678");
  await shows(2);
  assert.ok(button(words.nth(1, 1)));
  await find("1234");
  await shows(1);
  await fireEvent.click(button(words.nth(1, 2)));
  await shows(3);
  assert.ok(screen.getByText("580000000000001234"));
  assert.ok(screen.getByText(words.labelPages(3, 4)), "the page after is the same label's");
  await fireEvent.submit(finder().form);
  await shows(1);
  assert.equal(screen.queryByText(/^Pages \d/), null);

  await find("jy00000099 99");
  await shows(5);
});

test("an ID that is not there adds nothing, and leaves the box with the next page shown", async () => {
  opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await shows(1);
  await find("777");
  assert.equal(screen.getByRole("status").textContent.trim(), words.notHere);
  await fireEvent.submit(finder().form);
  await shows(1);
  assert.ok(button(words.addPage(1)).disabled, "the page shown is not the one sought");
  await fireEvent.click(button(words.after));
  await shows(2);
  assert.deepEqual([finder().value, button(words.addPage(2)).disabled], ["", false]);
});

test("a page is gone to by its number, and Add puts it in the list", async () => {
  opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await shows(1);
  assert.ok(screen.getByText(words.ofPages(35)));
  number().focus();
  const goTo = (typed) => fireEvent.input(number(), { target: { value: typed } });
  await goTo("12");
  await shows(12);
  await fireEvent.submit(number().form);
  await fireEvent.click(button(words.addPage(12)));
  assert.deepEqual(chips(), ["12"]);
  assert.equal(document.activeElement, number(), "back to the box last typed in");

  await goTo("7");
  await shows(7);
  for (const typed of ["41", "0", "x"]) {
    await goTo(typed);
    await fireEvent.blur(number());
    assert.deepEqual([number().value, button(words.addPage(7)).disabled], [typed, true], "page 7 is not the one meant");
  }
  await fireEvent.click(button(words.after));
  await shows(8);
  await goTo("");
  await fireEvent.blur(number());
  assert.deepEqual([number().value, button(words.addPage(8)).disabled], ["8", false], "nothing typed: the page shown");
});

test("a page that cannot be drawn says so", async () => {
  opened({
    reprint_page: () => {
      throw "no such page";
    },
  });
  await fireEvent.click(listed("2-A Sepatu"));
  await waitFor(() => assert.ok(screen.getByText(words.notDrawn(1))));
});

test("the page before or after is looked at and added; a chip shows its page", async () => {
  const { shell } = opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await find("5678");
  await shows(2);
  await fireEvent.click(button(words.after));
  await shows(3);
  assert.equal(screen.getByRole("status").textContent.trim(), "", "not the page found");
  await fireEvent.click(button(words.addPage(3)));
  assert.deepEqual(chips(), ["3"]);
  assert.deepEqual([button(words.addPage(3)).disabled, button(words.addPage(3)).title], [true, words.isListed]);
  assert.equal(document.activeElement, finder(), "for the next label");

  await fireEvent.click(button(words.before));
  await fireEvent.click(button(words.before));
  await shows(1);
  assert.ok(button(words.before).disabled);
  await fireEvent.click(button(words.addPage(1)));
  await add("35, 20-22");
  await shows(20);
  assert.deepEqual(chips(), ["1", "3", "20–22", "35"]);
  await fireEvent.click(button("35"));
  await shows(35);
  assert.ok(button(words.after).disabled);

  const viewed = [];
  shell.viewer.show = async (title, bytes, page) => viewed.push(page);
  await fireEvent.click(button(words.openPage));
  await waitFor(() => assert.deepEqual(viewed, [35]));
});

test("the list is gone through page by page; its × takes the page shown off and goes to the next one", async () => {
  const { calls, previews } = opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await shows(1);
  assert.equal(screen.queryByLabelText(words.next), null, "nothing to go through yet");
  await add("7, 9, 30-33");
  await shows(7);
  assert.ok(button(words.previous).disabled);
  await fireEvent.click(button(words.next));
  await shows(9);
  await fireEvent.click(button(words.next));
  await shows(30);
  await fireEvent.click(button(words.next));
  await shows(31);
  assert.deepEqual(marked(), ["30–33"]);
  await fireEvent.click(button(words.removePage));
  await shows(32);
  assert.deepEqual(chips(), ["7", "9", "30", "32–33"], "the range in two");
  await fireEvent.click(button(words.removePage), { detail: 2 });
  assert.deepEqual(chips(), ["7", "9", "30", "32–33"], "the second press of a double click deletes no other page");
  await fireEvent.click(button(words.previous));
  await shows(30);

  await fireEvent.click(button(words.next));
  await fireEvent.click(button(words.next));
  await fireEvent.click(button(words.removePage));
  await shows(33);
  assert.deepEqual(chips(), ["7", "9", "30", "32"]);
  assert.ok(button(words.next).disabled, "the end of the list");
  assert.deepEqual(marked(), [], "the page shown is in no chip");
  assert.deepEqual([button(words.removePage).disabled, button(words.removePage).title], [true, words.notListed]);
  await print();
  await waitFor(() => assert.equal(previews.length, 1));
  assert.deepEqual(reprints(calls)[0].pages, [7, 9, 30, 32]);

  await fireEvent.click(button("7"));
  for (const page of [7, 9, 30, 32]) await fireEvent.click(button(words.removePage));
  assert.equal(screen.queryByLabelText(words.next), null);
});

test("the page shown is not taken off while what is typed is another one", async () => {
  opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await add("7, 9");
  await shows(7);
  await fireEvent.input(number(), { target: { value: "41" } });
  assert.ok(button(words.removePage).disabled);
  await fireEvent.click(button(words.next));
  await shows(9);
  await find("777");
  assert.ok(button(words.removePage).disabled);
  await fireEvent.click(button(words.previous));
  await shows(7);
  assert.equal(button(words.removePage).disabled, false);
});

test("pages passed over quickly are not all drawn, and no picture stands under another page's number", async () => {
  const waiting = [];
  const { calls } = opened({
    reprint_page: ({ page }) => new Promise((done) => waiting.push(() => done(`data:${page}`))),
  });
  await fireEvent.click(listed("2-A Sepatu"));
  await waitFor(() => assert.equal(waiting.length, 1));
  for (let press = 0; press < 4; press += 1) await fireEvent.click(button(words.after));
  assert.equal(number().value, "5");
  waiting[0]();
  await waitFor(() => assert.equal(waiting.length, 2));
  assert.equal(picture(), null, "page 1 came, and page 5 is shown");
  waiting[1]();
  await waitFor(() => assert.equal(picture(), "data:5"));
  const drawn = calls.filter(({ command }) => command === "reprint_page").map(({ args }) => args.page);
  assert.deepEqual(drawn, [1, 5]);
});
