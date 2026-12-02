// The Search screen's state against a faked back end: the boxes become filter text, the rows come a
// page at a time, a tick and *Select all* choose orders, **Reprint** writes them or shows why
// nothing was kept, and **Export** and **Cancel** run with their progress.
//
// Run in `app/`: `npm test` (Node's own test runner; the project has no test framework).

import { test } from "node:test";
import assert from "node:assert/strict";

import { useBackend, useRunes } from "./tsModule.mjs";
import { searchSummary, texts } from "../src/texts.ts";
import { answerQuestions } from "./answers.mjs";

useRunes();
const { Search, detailLines, itemsText, reprintedMark, totalLine } = await import("../src/lib/search.svelte.ts");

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
  reprints: [],
  archived: false,
});

const page = (found, more = false, finished = !more) => ({
  loading: null,
  found,
  tickable: found,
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

test("the result line, a row's items and the fixed texts", () => {
  const words = texts.search;
  assert.equal(searchSummary(1, 1), "1 order in 1 batch");
  assert.equal(searchSummary(3, 2), "3 orders in 2 batches");
  assert.deepEqual([words.foundSoFar(200), words.foundSoFar(1200)], ["200+ orders found", "1,200+ orders found"]);
  assert.equal(words.cancelledAfter(37), "Search cancelled: 37 orders found");
  assert.equal(itemsText(row("580000000000000042")), "Sepatu ×2, Spion Beat ×1");
  assert.deepEqual([words.reprint, words.made(1, 2)], ["Reprint", "Reprint 1 written: 2 orders."]);
  assert.equal(words.noMatch, "No saved order matches.");
  assert.equal(texts.nav.search, "Search");
  assert.deepEqual(
    [words.selected(2, 3, true), words.selected(2, 200, false), words.allSelected(0), words.allSelected(2)],
    ["2 of 3 selected", "2 of 200+ selected", "All selected", "All but 2 selected"],
  );
  assert.deepEqual(
    [words.reprintedBefore(1), words.reprintedBefore(2)],
    ["1 of them was reprinted before", "2 of them were reprinted before"],
  );
  assert.deepEqual(
    [words.askAgain(1, 3), words.askAgain(2, 3)],
    [
      { title: "Reprint 3 orders?", body: "1 of them was reprinted before.", ok: "Reprint" },
      { title: "Reprint 3 orders?", body: "2 of them were reprinted before.", ok: "Reprint" },
    ],
  );
  assert.deepEqual(
    [words.askAll(1200, 0).body, words.askAll(1200, 3).body],
    ["Every order found is printed again.", "Every order found is printed again; 3 of them were reprinted before."],
  );
  assert.deepEqual(
    [
      words.progress("loading", 0, 0),
      words.progress("loading", 3, 31),
      words.progress("search", 2, 31),
      words.progress("export", 2, 31),
      words.progress("count", 2, 31),
      words.progress("reprint", 2, 31),
      words.progress("reprint", 31, 31),
    ],
    [
      "Reading the dates",
      "Reading the dates: date 3 of 31",
      "Searching: date 2 of 31",
      "Exporting: date 2 of 31",
      "Counting the orders: date 2 of 31",
      "Gathering the orders: date 2 of 31",
      "Writing the reprint",
    ],
  );
  assert.equal(reprintedMark(row("580000000000000042")), null);
  const twice = { ...row("580000000000000042"), reprints: [{ day: "2026-10-07", number: 1 }, { day: "2026-10-08", number: 2 }] };
  assert.deepEqual(reprintedMark(twice), {
    text: "Reprinted 2×",
    title: "Reprint 1 on Wed, 7 Oct\nReprint 2 on Thu, 8 Oct",
  });
});

test("a search finds rows, ticks choose them and Reprint writes them into today", async () => {
  let reprinted = 0;
  let refused = false;
  const calls = useBackend({
    tree_to_filter: () => 'tracking_id starts_with "JY"',
    search_orders: sends(two, page(2)),
    reprint: (args) =>
      refused
        ? { made: null, errors: ["page 2 of the reprint is not the source page."] }
        : { made: { number: 1, file: "Reprint 1 x2.pdf", path: "C:/r.pdf", orders: args.selection.orders.length }, errors: [] },
  });
  const search = new Search(() => "2026-10-07", () => "2026-10-27", () => (reprinted += 1));
  const [first] = search.tree.root.children;
  assert.deepEqual([first.field, first.operator], ["order_id", "contains"], "the first box: Order ID contains");

  await search.run();
  const asked = calls.find((call) => call.command === "search_orders").args;
  assert.deepEqual([asked.filter, asked.range, asked.newestFirst], [
    'tracking_id starts_with "JY"',
    { from: "2026-10-07", to: "2026-10-07" },
    false,
  ]);
  assert.deepEqual([search.page.found, search.rows.length, search.running], [2, 2, null]);

  search.toggle(search.rows[1]);
  assert.equal(search.isTicked(search.rows[1]), true);
  assert.equal(search.selectedText(), "1 of 2 selected");
  search.toggle(search.rows[0]);
  search.toggleTrace(search.rows[0]);
  assert.equal(search.isTraced(search.rows[0]), true);

  await search.reprint();
  const selection = calls.findLast((call) => call.command === "reprint").args.selection;
  assert.deepEqual(selection, {
    kind: "orders",
    orders: [
      { day: "2026-10-07", order_id: "580000000000000057" },
      { day: "2026-10-07", order_id: "580000000000000042" },
    ],
  });
  assert.equal(search.made.orders, 2);
  assert.equal(reprinted, 1, "the Day screen and the panel recount");
  assert.equal(search.ticked.size, 0, "the ticks clear once written");
  assert.equal(
    calls.filter((call) => !call.command.startsWith("plugin:")).at(-1).command,
    "search_orders",
    "the rows are searched again for their marks",
  );
  assert.notEqual(search.made, null, "the written line stays");

  refused = true;
  search.toggle(search.rows[0]);
  await search.reprint();
  assert.equal(search.made, null);
  assert.deepEqual(search.findings, ["page 2 of the reprint is not the source page."]);
  assert.equal(reprinted, 1, "nothing was kept, nothing to recount");

  // A change of dates clears the rows, so they always match what is shown.
  search.setPreset("week");
  assert.deepEqual([search.page, search.rows], [null, []]);
  assert.deepEqual(search.range, { from: "2026-10-21", to: "2026-10-27" }, "seven dates ending today");
  await search.reprint();
  assert.equal(calls.filter((call) => call.command === "reprint").length, 2, "no rows, no reprint");

  // *All days* sends no range; *Custom range* finds the dates shown before again.
  search.setPreset("all");
  await search.run();
  assert.equal(calls.findLast((call) => call.command === "search_orders").args.range, null);
  search.setPreset("custom");
  assert.deepEqual(search.range, { from: "2026-10-21", to: "2026-10-27" });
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

test("a filter that does not parse shows its error; while the dates are read it is asked again", async () => {
  useBackend({
    tree_to_filter: () => {
      throw "line 1, col 13: a value is missing";
    },
  });
  const broken = new Search(() => "2026-10-07", () => "2026-10-27", () => {});
  await broken.run();
  assert.equal(broken.error, "line 1, col 13: a value is missing");
  assert.equal(broken.busy, false);

  let asked = 0;
  useBackend({
    tree_to_filter: () => 'name contains "sepatu"',
    search_orders: (args) => {
      asked += 1;
      return asked === 1 ? { ...page(0), loading: { done: 3, all: 31 } } : sends(two, page(2))(args);
    },
  });
  const waiting = new Search(() => "2026-10-07", () => "2026-10-27", () => {});
  await waiting.run();
  assert.deepEqual(waiting.progress, { stage: "loading", done: 3, all: 31 });
  assert.equal(waiting.running, "search", "Cancel stays while the dates are read");
  assert.equal(waiting.page, null);
  await new Promise((resolve) => setTimeout(resolve, 600));
  assert.deepEqual([waiting.progress, waiting.running, waiting.page.found], [null, null, 2]);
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
  const search = new Search(() => "2026-10-07", () => "2026-10-27", () => {});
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
  search.selectAll(true);
  assert.deepEqual([search.all, search.ticked.size, search.allTicked()], [false, 2, true], "Select all ticks the rows shown");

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

test("the next page comes as the list nears its end; the dates still to read say 100+ found", async () => {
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
  const search = new Search(() => "2026-10-07", () => "2026-10-07", () => {});
  await search.run();
  assert.deepEqual([search.rows.length, search.page.more, search.page.finished], [100, true, false]);
  search.selectAll(true);
  assert.equal(search.isTicked(search.rows[99]), true);
  assert.equal(search.selectedText(), "All selected", "the count is not known until every date is read");
  await search.showMore();
  assert.equal(search.rows.length, 200);
  assert.equal(search.isTicked(search.rows[150]), true, "Select all takes the rows handed over later too");
  search.toggle(search.rows[150]);
  assert.deepEqual([search.someTicked(), search.selectedText()], [true, "249 of 250 selected"]);

  await search.showMore();
  assert.deepEqual([search.rows.length, search.page.more], [250, false]);
  await search.showMore();
  assert.equal(calls.filter((call) => call.command === "search_more").length, 2, "none asked for once none are left");
});

test("Select all reprints every order found but the ones unticked, counted first", async () => {
  let answer = true;
  const asked = answerQuestions(() => answer);
  const calls = useBackend({
    tree_to_filter: () => "",
    search_orders: sends(two, page(1200, true, false)),
    search_selection: (args) => {
      args.progress.onmessage({ done: 1, all: 2 });
      return { orders: 1199, reprinted_before: 3 };
    },
    reprint: () => ({ made: { number: 1, file: "Reprint 1 x1199.pdf", path: "C:/r.pdf", orders: 1199 }, errors: [] }),
  });
  const search = new Search(() => "2026-10-07", () => "2026-10-07", () => {});
  await search.run();
  search.selectAll(true);
  search.toggle(search.rows[0]);
  assert.equal(search.selectedText(), "All but 1 selected");
  assert.equal(search.reprintedBefore(), null, "counted over every date when Reprint is pressed");

  answer = false;
  await search.reprint();
  const except = [{ day: "2026-10-07", order_id: "580000000000000042" }];
  assert.deepEqual(calls.findLast((call) => call.command === "search_selection").args.except, except);
  assert.deepEqual(asked.at(-1), texts.search.askAll(1199, 3));
  assert.equal(calls.some((call) => call.command === "reprint"), false, "Cancel prints nothing");

  answer = true;
  await search.reprint();
  assert.deepEqual(calls.findLast((call) => call.command === "reprint").args.selection, { kind: "all", except });
  assert.equal(search.made.orders, 1199);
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
  const search = new Search(() => "2026-10-07", () => "2026-10-07", () => {});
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

test("one order found is ticked; an order reprinted before is printed again only when the owner says so", async () => {
  let answer = false;
  const asked = answerQuestions(() => answer);
  const before = { ...row("580000000000000042"), reprints: [{ day: "2026-10-07", number: 1 }] };
  const calls = useBackend({
    tree_to_filter: () => 'tracking_id starts_with "JY0000001234"',
    search_orders: sends([before], page(1)),
    reprint: () => ({ made: { number: 2, file: "Reprint 2 x1.pdf", path: "C:/r.pdf", orders: 1 }, errors: [] }),
  });
  const search = new Search(() => "2026-10-07", () => "2026-10-27", () => {});
  await search.run();
  assert.equal(search.isTicked(before), true, "a scanned tracking ID is one click from its reprint");
  assert.equal(search.reprintedBefore(), 1);
  assert.equal(search.someTicked(), false, "all of one is not some");

  await search.reprint();
  assert.deepEqual(asked, [{ title: "Reprint 1 order?", body: "It was reprinted before.", ok: "Reprint" }]);
  assert.equal(calls.some((call) => call.command === "reprint"), false, "Cancel prints nothing");
  assert.equal(search.isTicked(before), true, "the tick stays for another try");

  answer = true;
  await search.reprint();
  assert.equal(calls.filter((call) => call.command === "reprint").length, 1);
  assert.equal(search.made.number, 2);

  search.selectAll(true);
  search.clear();
  assert.deepEqual([search.all, search.ticked.size, search.anyTicked()], [false, 0, false]);
});

test("a click on a card opens its details and ticks nothing; a drag or a double click selects its text", async () => {
  useBackend({ tree_to_filter: () => "", search_orders: sends(two, page(2)) });
  const search = new Search(() => "2026-10-07", () => "2026-10-07", () => {});
  await search.run();
  const [first, second] = search.rows;
  search.clickCard(first, 1, false);
  assert.equal(search.isTraced(first), true, "a click opens the details");
  assert.equal(search.isTicked(first), false, "only the tick ticks");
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
  const search = new Search(() => "2026-10-07", () => "2026-10-07", () => {});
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
  assert.equal(itemsText(order), "Spion Beat — honda ×2");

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

test("Search opens again with the boxes it was left with, the dates from the viewed day; Reset starts over", () => {
  useBackend({});
  const first = new Search(() => "2026-10-07", () => "2026-10-27", () => {});
  first.reset();
  first.tree.root.children[0].value = "JY0000001234";
  first.setPreset("all");

  const again = new Search(() => "2026-10-08", () => "2026-10-27", () => {});
  assert.equal(again.tree.root.children[0].value, "JY0000001234", "the boxes are kept");
  assert.equal(again.preset, again.presets()[0], "the dates are not");
  assert.deepEqual(again.range, { from: "2026-10-08", to: "2026-10-08" });

  again.setPreset("all");
  again.reset();
  const [box] = again.tree.root.children;
  assert.deepEqual([again.tree.root.children.length, box.field, box.operator, box.value], [1, "order_id", "contains", ""]);
  assert.equal(again.preset, again.presets()[0]);
  assert.equal(again.page, null);
  const third = new Search(() => "2026-10-08", () => "2026-10-27", () => {});
  assert.equal(third.tree.root.children[0].value, "", "what Reset left is kept");
});

test("an order of an archived date takes no tick: Select all passes it over, one found is not ticked", async () => {
  const archived = { ...row("580000000000000099"), archived: true };
  useBackend({ tree_to_filter: () => "", search_orders: sends([...two, archived], { ...page(3), tickable: 2 }) });
  const search = new Search(() => "2026-10-07", () => "2026-10-07", () => {});
  await search.run();
  search.selectAll(true);
  assert.equal(search.isTicked(archived), false);
  assert.deepEqual([search.allTicked(), search.selectedText()], [true, "2 of 3 selected"]);

  useBackend({ tree_to_filter: () => "", search_orders: sends([archived], { ...page(1), tickable: 0 }) });
  await search.run();
  assert.equal(search.ticked.size, 0);
});

test("the Saved head searches again newest first", async () => {
  const calls = useBackend({ tree_to_filter: () => "", search_orders: sends(two, page(2)) });
  const search = new Search(() => "2026-10-07", () => "2026-10-07", () => {});
  await search.toggleOrder();
  assert.equal(calls.some((call) => call.command === "search_orders"), false, "nothing shown, nothing searched");
  await search.run();
  await search.toggleOrder();
  assert.equal(calls.findLast((call) => call.command === "search_orders").args.newestFirst, false);
  assert.equal(calls.filter((call) => call.command === "search_orders").length, 2);
});
