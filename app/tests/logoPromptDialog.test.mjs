// @vitest-environment jsdom

// The logo prompt drawn: the logo as printed and the label page it is on, so the owner sees where
// it is printed; a tag shows its page too; a page that could not be read is left out.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { render, screen, cleanup } from "@testing-library/svelte";

import { texts } from "../src/texts.ts";

const { default: LogoPrompt } = await import("../src/lib/LogoPrompt.svelte");

const draw = (logo) =>
  render(LogoPrompt, { logo, couriers: ["J&T Express"], onAnswer: () => {}, onSkipAll: () => {} });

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
