// @vitest-environment jsdom
// The Search screen drawn against a faked back end: the cards of a date show while the rest are still
// read, and the end of the list asks for the next page as long as it stays in view.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";

const { default: SearchScreen } = await import("../src/lib/SearchScreen.svelte");
const { texts } = await import("../src/texts.ts");

// As a browser does: told once when it starts to watch, and again only when that changes, which here
// is never, as the end of the list stays in view.
globalThis.IntersectionObserver = class {
  constructor(told) {
    this.told = told;
  }
  observe() {
    queueMicrotask(() => this.told([{ isIntersecting: true }]));
  }
  disconnect() {}
};

const row = (order_id) => ({
  day: "2026-10-07",
  order_id,
  other_order_ids: [],
  tracking_id: "JY0000001234",
  courier: "jnt",
  shop: null,
  account: "toko_contoh",
  items: [{ name: "Sepatu", variant: "", quantity: 1, sku: null }],
  total_quantity: 1,
  ship_by: null,
  area: { province: null, city: null, district: null },
  weight: "not_printed",
  batch: 1,
  batch_time: "09:15",
  group: "1-A",
  group_name: "Sepatu",
  file: "1-A Sepatu x1.pdf",
  first_page: 1,
  last_page: 1,
  input: "labels_1.pdf",
  input_hash: "3f1c0a9be2d4",
  input_first_page: 1,
  input_last_page: 1,
  archived: false,
  saved_again: null,
  opens_input: false,
  stored_input: "1 Input 01 3f1c0a9be2d4.pdf",
});

const at = (found, more) => ({ found, batches: 1, finished: !more, more });
const commands = {
  tree_to_filter: () => "",
  rules_list: () => ({ rules: [], text: "", couriers: [], draft_rule: null }),
  accounts_list: () => [],
  search_close: () => null,
};
const open = async () => {
  render(SearchScreen, { props: { day: "2026-10-07", today: "2026-10-07", onOpenOutput: () => {} } });
  await fireEvent.click(screen.getByRole("button", { name: texts.search.search }));
};

test("the cards of a date show while the other dates are still read", async () => {
  let news;
  let answer;
  useBackend({
    ...commands,
    search_orders: (args) => {
      news = args.news;
      return new Promise((resolve) => (answer = resolve));
    },
  });
  await open();
  await waitFor(() => assert.ok(news));
  news.onmessage({ done: 1, all: 31, rows: [row("580000000000000042")] });
  await screen.findByText("580000000000000042");
  screen.getByText(texts.search.foundSoFar(1));
  screen.getByText(texts.search.progress("search", 1, 31));
  const button = (name) => screen.getByRole("button", { name });
  const greyed = [button(texts.search.reset), button(texts.search.export)];
  for (const grey of greyed) assert.deepEqual([grey.disabled, grey.title], [true, texts.search.notWhile.search]);
  assert.equal(button(texts.search.columns.saved).title, texts.search.newestFirst, "what a click does");
  answer(at(1, false));
  await waitFor(() => assert.equal(screen.queryByText(texts.search.foundSoFar(1)), null));
  assert.deepEqual(greyed.map((live) => [live.disabled, live.title]), [
    [false, ""],
    [false, texts.search.exportTitle],
  ]);
  screen.getByText("580000000000000042");
});

test("pages come until none are left while the end of the list stays in view", async () => {
  const left = ["580000000000000057", "580000000000000061"];
  const calls = useBackend({
    ...commands,
    search_orders: (args) => {
      args.news.onmessage({ done: 1, all: 3, rows: [row("580000000000000042")] });
      return at(1, true);
    },
    search_more: async (args) => {
      args.news.onmessage({ done: 2, all: 3, rows: [row(left.shift())] });
      // The answer comes after the news is drawn, as it does over the bridge.
      await new Promise((resolve) => setTimeout(resolve, 20));
      return at(3 - left.length, left.length > 0);
    },
  });
  await open();
  await screen.findByText("580000000000000061");
  assert.equal(calls.filter((call) => call.command === "search_more").length, 2);
});

test("a page that fails is said once and not asked for again", async () => {
  const calls = useBackend({
    ...commands,
    search_orders: (args) => {
      args.news.onmessage({ done: 1, all: 3, rows: [row("580000000000000042")] });
      return at(1, true);
    },
    search_more: () => {
      throw "Cannot read the date.";
    },
  });
  await open();
  await screen.findByText("Cannot read the date.");
  await new Promise((resolve) => setTimeout(resolve, 50));
  assert.equal(calls.filter((call) => call.command === "search_more").length, 1);
  screen.getByText("580000000000000042");
});
