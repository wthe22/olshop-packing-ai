// The Search screen's state against a faked back end: the boxes become filter text, the rows come a
// page at a time, a click opens a card's details, and **Export** and **Cancel** run with their
// progress.
//
// Run in `app/`: `npm test`.

import { test } from "vitest";
import assert from "node:assert/strict";

import { useBackend } from "./backend.mjs";
import { searchSummary, texts } from "../src/texts.ts";

const { Search, detailLines, totalLine } = await import("../src/lib/search.svelte.ts");

const row = (order_id, group = "1-A") => ({
  day: "2026-10-07",
  order_id,
  tracking_id: "JY0000001234",
  courier: "jnt",
  items: [
    { name: "Sepatu", quantity: 2 },
    { name: "Spion Beat", quantity: 1 },
  ],
  batch: 1,
  group,
  file: `${group} Sepatu x2.pdf`,
  archived: false,
  saved_again: null,
});

const page = (found, more = false, finished = !more) => ({
  found,
  batches: 1,
  finished,
  more,
});

// A faked search command: `rows` sent as the news of one date read, then `answer`.
const sends = (rows, answer) => (args) => {
  args.news.onmessage({ done: 1, all: 1, rows });
  return answer;
};

const two = [row("580000000000000042"), row("580000000000000057")];
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

test("the result line and the fixed texts", () => {
  const words = texts.search;
  assert.equal(searchSummary(1, 1), "1 order in 1 batch");
  assert.equal(searchSummary(3, 2), "3 orders in 2 batches");
  assert.deepEqual([words.foundSoFar(200), words.foundSoFar(1200)], ["200+ orders found", "1,200+ orders found"]);
  assert.equal(words.cancelledAfter(37), "Search cancelled: 37 orders found");
  assert.equal(words.noMatch, "No saved order matches.");
  assert.equal(texts.nav.search, "Search");
  assert.deepEqual(
    [words.progress("search", 0, 0), words.progress("search", 2, 31), words.progress("export", 2, 31)],
    ["Searching", "Searching: date 2 of 31", "Exporting: date 2 of 31"],
  );
});

test("a search finds the rows the boxes match on the dates chosen", async () => {
  const calls = useBackend({
    tree_to_filter: () => 'tracking_id starts_with "JY"',
    search_orders: sends(two, page(2)),
  });
  const search = new Search(() => "2026-10-07", () => "2026-10-27");
  const boxes = search.tree.root.children.map((box) => [box.field, box.operator, box.value]);
  assert.deepEqual(
    boxes,
    [["order_id", "contains", ""], ["tracking_id", "contains", ""]],
    "the first boxes: Order ID and Tracking ID, contains",
  );
  assert.deepEqual([search.preset, search.range], ["week", { from: "2026-10-21", to: "2026-10-27" }], "the last 7 days");

  await search.run();
  const asked = calls.find((call) => call.command === "search_orders").args;
  assert.deepEqual([asked.filter, asked.range, asked.newestFirst], [
    'tracking_id starts_with "JY"',
    { from: "2026-10-21", to: "2026-10-27" },
    false,
  ]);
  assert.deepEqual([search.page.found, search.rows.length, search.running], [2, 2, null]);

  search.toggleTrace(search.rows[0]);
  assert.equal(search.isTraced(search.rows[0]), true);

  // A change of dates clears the rows and the open details, so they always match what is shown.
  search.setPreset("month");
  assert.deepEqual([search.page, search.rows, search.traced.size], [null, [], 0]);
  assert.deepEqual(search.range, { from: "2026-09-28", to: "2026-10-27" }, "thirty dates ending today");

  // *All days* sends no range; *Custom range* finds the dates shown before again.
  search.setPreset("all");
  await search.run();
  assert.equal(calls.findLast((call) => call.command === "search_orders").args.range, null);
  search.setPreset("custom");
  assert.deepEqual(search.range, { from: "2026-09-28", to: "2026-10-27" });
  // A date picked by hand makes the range the owner's own.
  search.setPreset("yesterday");
  search.setRange({ ...search.range, from: "2026-10-01" });
  assert.equal(search.preset, "custom");
  await search.run();
  assert.deepEqual(calls.findLast((call) => call.command === "search_orders").args.range, {
    from: "2026-10-01",
    to: "2026-10-26",
  });
});

test("a filter that does not parse shows its error", async () => {
  useBackend({
    tree_to_filter: () => {
      throw "line 1, col 13: a value is missing";
    },
  });
  const broken = new Search(() => "2026-10-07", () => "2026-10-27");
  await broken.run();
  assert.equal(broken.error, "line 1, col 13: a value is missing");
  assert.equal(broken.busy, false);
});

test("Cancel stops a search: the rows it handed over stay and no more come", async () => {
  let answer;
  let send;
  const calls = useBackend({
    tree_to_filter: () => "",
    search_orders: (args) => {
      send = args.news.onmessage;
      return new Promise((resolve, reject) => (answer = { resolve, reject }));
    },
    search_cancel: () => null,
  });
  const search = new Search(() => "2026-10-07", () => "2026-10-27");
  const running = search.run();
  await tick();
  assert.equal(search.running, "search");
  assert.equal(search.progress, null, "a moving bar until the first date is told");
  send({ done: 2, all: 31, rows: [] });
  assert.deepEqual(search.progress, { stage: "search", done: 2, all: 31 });
  send({ done: 3, all: 31, rows: two });
  await search.cancel();
  assert.equal(calls.filter((call) => call.command === "search_cancel").length, 1);
  assert.deepEqual([search.running, search.progress, search.cancelled], [null, null, true]);
  assert.deepEqual([search.page.found, search.page.more, search.rows.length], [2, false, 2]);
  send({ done: 4, all: 31, rows: [row("580000000000000099")] });
  answer.reject("The search was stopped.");
  await running;
  assert.deepEqual([search.rows.length, search.error], [2, null], "a stopped search's news and error are dropped");

  // Cancelled before a row came, it shows nothing; a change of the boxes stops a search too.
  const empty = search.run();
  await tick();
  await search.cancel();
  answer.resolve(page(2));
  await empty;
  assert.equal(search.page, null);
  const again = search.run();
  await tick();
  search.edited();
  assert.equal(calls.filter((call) => call.command === "search_cancel").length, 3);
  answer.resolve(page(2));
  await again;
  assert.equal(search.page, null);
});

test("the next page comes as the list nears its end, and none once none are left", async () => {
  const many = (from, n) => Array.from({ length: n }, (_, i) => row(`5800000000000${String(from + i).padStart(5, "0")}`));
  const pages = [
    [many(100, 100), page(250, true, true)],
    [many(200, 50), page(250)],
  ];
  const calls = useBackend({
    tree_to_filter: () => "",
    search_orders: sends(many(0, 100), page(200, true, false)),
    search_more: (args) => sends(...pages.shift())(args),
  });
  const search = new Search(() => "2026-10-07", () => "2026-10-07");
  await search.run();
  assert.deepEqual([search.rows.length, search.page.more, search.page.finished], [100, true, false]);
  await search.showMore();
  assert.deepEqual([search.rows.length, search.page.found, search.page.finished], [200, 250, true]);

  await search.showMore();
  assert.deepEqual([search.rows.length, search.page.more], [250, false]);
  await search.showMore();
  assert.equal(calls.filter((call) => call.command === "search_more").length, 2, "none asked for once none are left");
});

test("Export writes every order found into the file chosen, with its progress", async () => {
  let chosen = "C:/out/Search 2026-10-07.csv";
  const calls = useBackend({
    tree_to_filter: () => "",
    search_orders: sends(two, page(2)),
    "plugin:dialog|save": () => chosen,
    search_export: (args) => {
      args.progress.onmessage({ done: 1, all: 1 });
      return null;
    },
  });
  const search = new Search(() => "2026-10-07", () => "2026-10-07");
  await search.exportCsv();
  assert.equal(calls.some((call) => call.command === "plugin:dialog|save"), false, "nothing found, nothing to export");
  await search.run();
  await search.exportCsv();
  assert.equal(calls.findLast((call) => call.command === "search_export").args.path, chosen);
  assert.deepEqual([search.exported, search.running], ["Search 2026-10-07.csv", null]);
  chosen = null;
  await search.exportCsv();
  assert.equal(calls.filter((call) => call.command === "search_export").length, 1, "no file chosen, none written");
});

test("a click on a card opens its details; a drag or a double click selects its text", async () => {
  useBackend({ tree_to_filter: () => "", search_orders: sends(two, page(2)) });
  const search = new Search(() => "2026-10-07", () => "2026-10-07");
  await search.run();
  const [first, second] = search.rows;
  search.clickCard(first, 1, false);
  assert.equal(search.isTraced(first), true, "a click opens the details");
  search.clickCard(first, 1, true);
  assert.equal(search.isTraced(first), true, "a drag that selected text leaves them open");
  search.clickCard(second, 1, false);
  search.clickCard(second, 2, true);
  assert.equal(search.isTraced(second), false, "a double click undoes its first click");
  search.clickCard(second, 3, true);
  assert.equal(search.isTraced(second), false, "a triple click changes nothing");
  search.clickCard(first, 2, true);
  assert.equal(search.isTraced(first), true, "a second click on another card's double click undoes nothing");
  search.clickCard(first, 1, false);
  assert.equal(search.isTraced(first), false, "a click closes them again");
});

test("the Courier box lists the couriers of the rules, and a card names its page", async () => {
  const couriers = [{ code: "jnt", name: "J&T Express" }];
  useBackend({ rules_list: () => ({ rules: ["default"], text: "", couriers, draft_rule: null }) });
  const search = new Search(() => "2026-10-07", () => "2026-10-07");
  await search.loadCouriers();
  assert.deepEqual(search.couriers, couriers);
  assert.deepEqual(
    [texts.search.pages(14, 14), texts.search.pages(14, 15), texts.search.noCourier],
    ["page 14", "pages 14–15", "Unknown"],
  );
  assert.equal(texts.search.hash("e731bbe96035"), "SHA256: e731bbe96035");

  useBackend({});
  await search.loadCouriers();
  assert.match(search.error, /rules_list/, "a failed load is shown");
});

test("a card shows the Qty Total only when it says more; its details say what the head does not", () => {
  const order = {
    ...row("580000000000000042"),
    account: "Toko Alfa",
    shop: "Toko Alfa Cabang",
    items: [{ name: "Spion Beat", variant: "honda", quantity: 2, sku: "SKU-01" }],
    ship_by: null,
    total_quantity: 2,
    area: { province: "JAWA BARAT", city: "KOTA CONTOH", district: null },
    weight: "not_printed",
  };
  assert.equal(totalLine(order), null, "one line of the whole total says it already");
  assert.equal(totalLine({ ...order, total_quantity: 3 }), 3, "a total its line does not add up to");
  assert.equal(totalLine({ ...row("580000000000000042"), total_quantity: null }), null, "no Qty Total printed");
  assert.equal(totalLine({ ...row("580000000000000042"), total_quantity: 3 }), 3, "several lines");

  const lines = (row) => detailLines(row).map((line) => [line.head, line.text]);
  assert.deepEqual(lines({ ...order, ship_by: "2026-10-08", weight: { grams: 1250 } }), [
    ["Address", "JAWA BARAT, KOTA CONTOH"],
    ["Ship by", "Thu, 8 Oct 2026"],
    ["Weight", "1,250 g"],
    ["Account", "Toko Alfa"],
  ]);
  const instant = { ...order, shop: "Toko Alfa", tracking_id: "12AB" };
  assert.deepEqual(
    lines(instant),
    [["Address", "JAWA BARAT, KOTA CONTOH"]],
    "what the label does not print is left out, and the account the shop is named after is not said again",
  );
  const empty = { province: null, city: null, district: null };
  assert.deepEqual(lines({ ...order, shop: null, area: empty, weight: "not_printed" }), []);
});

test("Search opens again with the boxes it was left with, the dates the last 7 days; Reset starts over", () => {
  useBackend({});
  const first = new Search(() => "2026-10-07", () => "2026-10-27");
  first.reset();
  first.tree.root.children[0].value = "JY0000001234";
  first.setPreset("all");

  const again = new Search(() => "2026-10-08", () => "2026-10-27");
  assert.equal(again.tree.root.children[0].value, "JY0000001234", "the boxes are kept");
  assert.equal(again.preset, "week", "the dates are not");
  assert.deepEqual(again.range, { from: "2026-10-21", to: "2026-10-27" });

  again.setPreset("all");
  again.reset();
  const [box] = again.tree.root.children;
  assert.deepEqual([again.tree.root.children.length, box.field, box.operator, box.value], [2, "order_id", "contains", ""]);
  assert.equal(again.preset, "week");
  assert.equal(again.page, null);
  const third = new Search(() => "2026-10-08", () => "2026-10-27");
  assert.equal(third.tree.root.children[0].value, "", "what Reset left is kept");
});

test("the Saved head searches again newest first", async () => {
  const calls = useBackend({ tree_to_filter: () => "", search_orders: sends(two, page(2)) });
  const search = new Search(() => "2026-10-07", () => "2026-10-07");
  await search.toggleOrder();
  assert.equal(calls.some((call) => call.command === "search_orders"), false, "nothing shown, nothing searched");
  await search.run();
  await search.toggleOrder();
  assert.equal(calls.findLast((call) => call.command === "search_orders").args.newestFirst, false);
  assert.equal(calls.filter((call) => call.command === "search_orders").length, 2);
});
