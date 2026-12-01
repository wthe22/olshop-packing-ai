// Search's **Export**: the CSV text of the rows (one line per item line, the order's columns on its
// first line only), and the export run against a faked back end and Save dialog.
//
// Run in `app/`: `npm test` (Node's own test runner; the project has no test framework).

import { test } from "node:test";
import assert from "node:assert/strict";

import { useBackend, useRunes } from "./tsModule.mjs";

useRunes();
const { searchCsv } = await import("../src/lib/searchCsv.ts");
const { Search } = await import("../src/lib/search.svelte.ts");

const row = (order_id, items) => ({
  day: "2026-10-07",
  order_id,
  account: "Toko Alfa",
  shop: "Toko Alfa",
  tracking_id: "JY0000001234",
  courier: "J&T Express",
  items,
  ship_by: "2026-10-08",
  total_quantity: 3,
  area: { province: "JAWA BARAT", city: "KOTA CONTOH", district: null },
  weight: { grams: 490 },
  batch: 2,
  group: "2-B",
  group_name: "Sepatu",
  file: "2-B Sepatu x2.pdf",
  first_page: 14,
  last_page: 15,
  batch_time: "09:12",
  input: "labels pagi.pdf",
  input_hash: "e731bbe96035",
  input_first_page: 3,
  input_last_page: 3,
  reprints: [{ day: "2026-10-08", number: 1 }],
  archived: false,
});

const head =
  "Date,Saved,Account,Shop,Order ID,Courier,Tracking ID,Batch,Group,Group name,Pages,Province,City,District," +
  "Ship by,Weight (g),Qty Total,Input file,Input pages,Reprinted,Quantity,Product name,Variation,Seller SKU";

test("one line per item line; the order's columns on its first line only", () => {
  const two = row("580000000000000042", [
    { name: "Sepatu Standar, Samping", variant: "Hitam", quantity: 2, sku: "SST-01" },
    { name: 'Spion "Beat"', variant: "", quantity: 1, sku: null },
  ]);
  const bare = {
    ...row("580000000000000057", [{ name: "Jok", variant: "Merah", quantity: 1, sku: "JOK-01" }]),
    shop: null,
    courier: null,
    tracking_id: null,
    ship_by: null,
    total_quantity: null,
    weight: "not_printed",
    first_page: 3,
    last_page: 3,
    reprints: [],
  };
  const blank = ",".repeat(19);
  assert.equal(
    searchCsv([two, bare]),
    [
      head,
      '2026-10-07,09:12,Toko Alfa,Toko Alfa,580000000000000042,J&T Express,JY0000001234,2,2-B,Sepatu,14-15,JAWA BARAT,KOTA CONTOH,,2026-10-08,490,3,labels pagi.pdf,3,1,2,"Sepatu Standar, Samping",Hitam,SST-01',
      `${blank},1,"Spion ""Beat""",,`,
      "2026-10-07,09:12,Toko Alfa,,580000000000000057,,,2,2-B,Sepatu,3,JAWA BARAT,KOTA CONTOH,,,,,labels pagi.pdf,3,0,1,Jok,Merah,JOK-01",
      "",
    ].join("\r\n"),
  );
  assert.equal(searchCsv([]), `${head}\r\n`, "no rows: the heads alone");
  const none = searchCsv([row("580000000000000061", [])]).split("\r\n")[1];
  assert.ok(none.endsWith(",1,,,,"), "an order with no items keeps one line, its item cells blank");
});

test("Export writes the rows as shown into the file the owner names; Cancel writes nothing", async () => {
  let picked = "C:\\Users\\Owner\\Search 2026-10-27.csv";
  const one = row("580000000000000042", [{ name: "Jok", variant: "", quantity: 1, sku: null }]);
  const calls = useBackend({
    tree_to_filter: () => "",
    search_orders: () => ({ loading: false, orders: 1, batches: 1, rows: [one] }),
    "plugin:dialog|save": () => picked,
    search_export: () => null,
  });
  const search = new Search(() => "2026-10-07", () => "2026-10-27", () => {});
  await search.exportCsv();
  assert.equal(calls.length, 0, "no rows: nothing is asked");

  await search.run();
  await search.exportCsv();
  const asked = calls.find((call) => call.command === "plugin:dialog|save").args.options;
  assert.equal(asked.defaultPath, "Search 2026-10-27.csv");
  const written = calls.find((call) => call.command === "search_export").args;
  assert.equal(written.path, picked);
  assert.equal(written.text, searchCsv([one]));
  assert.equal(search.exported, "Search 2026-10-27.csv");

  await search.run();
  assert.equal(search.exported, null, "a new search clears the line");
  picked = null;
  await search.exportCsv();
  assert.equal(calls.filter((call) => call.command === "search_export").length, 1, "Cancel writes nothing");
});
