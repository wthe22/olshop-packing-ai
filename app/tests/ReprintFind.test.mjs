// @vitest-environment jsdom
// The Reprint screen's page shown: found by a part of an ID, by its number, by the page before or after or by the
// keys ← and →, drawn, and added to the list. The back end is faked (reprintKit.mjs).
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import {
  words,
  confirmBox,
  Overlay,
  opened,
  button,
  listed,
  box,
  finder,
  find,
  number,
  picture,
  shows,
  chips,
  add,
  order,
} from "./reprintKit.mjs";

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

test("a label for two orders is found by either Order ID and shows both", async () => {
  const two = order(2, 2, "580000000000000002", "JY0000005678", ["580000000000000007"]);
  opened({ reprint_orders: () => [order(1, 1, "580000000000000001", null), two] });
  await fireEvent.click(listed("2-A Sepatu"));
  await shows(1);
  await find("0007");
  await shows(2);
  assert.ok(button(words.nth(1, 1)));
  assert.ok(screen.getByText("580000000000000002") && screen.getByText("580000000000000007"));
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

test("the arrows with a bar go to the first and the last page, and are off there", async () => {
  opened();
  await fireEvent.click(listed("2-A"));
  await shows(1);
  assert.ok(button(words.first).disabled);
  await fireEvent.click(button(words.last));
  await shows(35);
  assert.ok(button(words.last).disabled && button(words.after).disabled);
  await fireEvent.click(button(words.first));
  await shows(1);
});

test("the keys ← and → go through the pages of the PDF as its arrows do, but not in a box", async () => {
  opened();
  await fireEvent.click(listed("2-A Sepatu"));
  await shows(1);
  const press = (key, target = document.body, more = {}) => fireEvent.keyDown(target, { key, ...more });
  await press("ArrowLeft");
  assert.equal(number().value, "1", "the first page");
  await press("ArrowRight");
  await shows(2);
  await press("ArrowRight", document.body, { shiftKey: true });
  for (const target of [finder(), number(), box()]) await press("ArrowRight", target);
  assert.equal(number().value, "2", "the caret moves in a box");
  await press("ArrowLeft", button(words.after));
  await shows(1);

  await add("35");
  await shows(35);
  await press("ArrowRight");
  assert.equal(number().value, "35", "the last page");
  await press("ArrowLeft");
  await shows(34);
  assert.deepEqual(chips(), ["35"], "the list is not gone through");

  confirmBox.question = words.askDiscard(1, "2-A");
  await press("ArrowLeft");
  confirmBox.question = null;
  const children = createRawSnippet(() => ({ render: () => "<p></p>" }));
  const viewer = render(Overlay, { props: { title: "2-A Sepatu x34.pdf", onClose: () => {}, children } });
  await press("ArrowLeft");
  assert.equal(number().value, "34", "nothing turns under a question or another screen");
  viewer.unmount();
  await press("ArrowLeft");
  await shows(33);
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
