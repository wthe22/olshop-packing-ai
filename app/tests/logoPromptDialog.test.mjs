// @vitest-environment jsdom

// The logo prompt drawn: the logo as printed and the label page it is on, so the owner sees where
// it is printed; a tag shows its page too; a page that could not be read is left out. **New courier**
// opens the courier form in place of the answers, its tracking-ID form drafted from the label. A
// label profile's button is its courier, with the profile's name when the courier has others on.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, cleanup } from "@testing-library/svelte";

import { texts } from "../src/texts.ts";

const { default: LogoPrompt } = await import("../src/lib/LogoPrompt.svelte");

const on = (courier, courier_name, name) => ({ courier, courier_name, name });
const draw = (logo, onNewCourier = async () => null, profiles = [on("jnt", "J&T Express", "Default")], onAnswer = () => {}) =>
  render(LogoPrompt, { logo, profiles, taken: ["jnt", "j-t-express"], onAnswer, onNewCourier, endLabel: "Close", onEnd: () => {} });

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

test("New courier drafts its ID from the name and the form from the label, says they fit, and sends them", async () => {
  const sent = [];
  draw(logo, async (edit) => {
    sent.push(edit);
    return "Another courier has that name.";
  });
  await fireEvent.click(screen.getByRole("button", { name: words.newCourier }));
  assert.equal(screen.queryByRole("button", { name: "J&T Express" }), null, "the form stands in place of the answers");
  const [name, id, form] = screen.getAllByRole("textbox");
  assert.equal(form.value, "TG\\d{10}");
  assert.ok(screen.getByText(words.fits("TG0000001234")));
  const add = screen.getByRole("button", { name: words.add });
  assert.equal(add.disabled, true, "a courier needs a name");

  await fireEvent.input(form, { target: { value: "TG\\d{9}" } });
  assert.ok(screen.getByText(words.fitsNot("TG0000001234")));
  await fireEvent.input(form, { target: { value: "TG\\d{10" } });
  assert.ok(screen.getByText(words.notRegex));
  await fireEvent.input(form, { target: { value: "TG\\d{10}" } });
  await fireEvent.input(name, { target: { value: " J&T Express " } });
  assert.equal(id.value, "j-t-express-2", "drafted from the name, past the IDs taken");
  await fireEvent.input(id, { target: { value: "jnt" } });
  assert.ok(screen.getByText(words.codeTaken));
  assert.equal(add.disabled, true, "another courier's ID");
  await fireEvent.input(id, { target: { value: "J&T" } });
  assert.ok(screen.getByText(words.notCode));
  await fireEvent.input(id, { target: { value: " jnt-2 " } });
  assert.ok(screen.getByText(words.codeHint));
  await fireEvent.click(add);
  await screen.findByText("Another courier has that name.");
  assert.deepEqual(sent, [{ code: "jnt-2", name: "J&T Express", tracking_id: "TG\\d{10}" }]);

  await fireEvent.keyDown(window, { key: "Escape" });
  assert.ok(screen.getByRole("button", { name: "J&T Express" }), "Esc goes back to the answers");
  cleanup();
});

test("a profile's button is its courier, with the profile's name beside others of that courier, each courier's together and A–Z; it answers both", async () => {
  const answers = [];
  const profiles = [
    on("spx", "SPX", "Hemat"),
    on("jnt", "J&T Express", "Default"),
    on("spx", "SPX", "default 10"),
    on("spx", "SPX", "Default 2"),
  ];
  draw(logo, undefined, profiles, (answer) => answers.push(answer));
  const names = screen.getAllByRole("button").map((button) => button.textContent.trim());
  assert.deepEqual(names.slice(0, 4), [
    texts.logo.profile("SPX", "Default 2", false),
    texts.logo.profile("SPX", "default 10", false),
    texts.logo.profile("SPX", "Hemat", false),
    "J&T Express",
  ]);
  assert.equal(texts.logo.profile("SPX", "Hemat", false), "SPX · Hemat");
  await fireEvent.click(screen.getByRole("button", { name: "SPX · Hemat" }));
  await fireEvent.click(screen.getByRole("button", { name: "J&T Express" }));
  assert.deepEqual(answers, [
    { kind: "profile", courier: "spx", name: "Hemat" },
    { kind: "profile", courier: "jnt", name: "Default" },
  ]);
  cleanup();
});
