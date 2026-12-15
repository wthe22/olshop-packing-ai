// @vitest-environment jsdom

// The logo prompt drawn: the logo as printed and the label page it is on, so the owner sees where
// it is printed; a tag shows its page too; a page that could not be read is left out. **New courier**
// opens the courier form in place of the answers, its tracking-ID form drafted from the label.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, cleanup } from "@testing-library/svelte";

import { texts } from "../src/texts.ts";

const { default: LogoPrompt } = await import("../src/lib/LogoPrompt.svelte");

const draw = (logo, onNewCourier = async () => null) =>
  render(LogoPrompt, { logo, couriers: ["J&T Express"], onAnswer: () => {}, onNewCourier, onSkipAll: () => {} });

const words = texts.couriers;
const logo = { hash: "0123456789abcdef", pages: 1, orders: 1, picture: null, page: null, tracking_id: "TG0000001234" };

test("a logo shows the label page it is on, and a tag its page; none when the page was not read", () => {
  draw({ hash: "0123456789abcdef", pages: 2, orders: 2, picture: "data:image/png;base64,logo", page: "data:image/png;base64,page" });
  assert.equal(screen.getByAltText(texts.logo.page).getAttribute("src"), "data:image/png;base64,page");
  cleanup();

  draw({ tag: "SAMEDAY", pages: 1, orders: 1, page: "data:image/png;base64,tag" });
  assert.equal(screen.getByAltText(texts.logo.page).getAttribute("src"), "data:image/png;base64,tag");
  cleanup();

  draw({ hash: "0123456789abcdef", pages: 2, orders: 2, picture: null, page: null });
  assert.equal(screen.queryByAltText(texts.logo.page), null);
  cleanup();
});

test("New courier drafts the form from the label, says it fits, and sends the name and form", async () => {
  const sent = [];
  draw(logo, async (edit) => {
    sent.push(edit);
    return "Another courier has that name.";
  });
  await fireEvent.click(screen.getByRole("button", { name: words.newCourier }));
  assert.equal(screen.queryByRole("button", { name: "J&T Express" }), null, "the form stands in place of the answers");
  const [name, form] = screen.getAllByRole("textbox");
  assert.equal(form.value, "TG\\d{10}");
  assert.ok(screen.getByText(words.fits("TG0000001234")));
  const add = screen.getByRole("button", { name: words.add });
  assert.equal(add.disabled, true, "a courier needs a name");

  await fireEvent.input(form, { target: { value: "TG\\d{9}" } });
  assert.ok(screen.getByText(words.fitsNot("TG0000001234")));
  await fireEvent.input(form, { target: { value: "TG\\d{10" } });
  assert.ok(screen.getByText(words.notRegex));
  await fireEvent.input(form, { target: { value: "TG\\d{10}" } });
  await fireEvent.input(name, { target: { value: " JNE " } });
  await fireEvent.click(add);
  await screen.findByText("Another courier has that name.");
  assert.deepEqual(sent, [{ name: "JNE", tracking_id: "TG\\d{10}" }]);

  await fireEvent.keyDown(window, { key: "Escape" });
  assert.ok(screen.getByRole("button", { name: "J&T Express" }), "Esc goes back to the answers");
  cleanup();
});

test("a tag's New courier asks only the name", async () => {
  const sent = [];
  draw({ tag: "SAMEDAY", pages: 1, orders: 1, page: null }, async (edit) => {
    sent.push(edit);
    return null;
  });
  await fireEvent.click(screen.getByRole("button", { name: words.newCourier }));
  const boxes = screen.getAllByRole("textbox");
  assert.equal(boxes.length, 1);
  await fireEvent.input(boxes[0], { target: { value: "Kurir Kilat" } });
  await fireEvent.click(screen.getByRole("button", { name: words.add }));
  assert.deepEqual(sent, [{ name: "Kurir Kilat", tracking_id: null }]);
  cleanup();
});
