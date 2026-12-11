// The texts of the Check data page (check-data.md): each date's labels read again and compared with
// its saved orders, the batches and sort rules with no label order, and **Fix**; part of `texts`
// (`texts.check`).

import type { Question } from "./lib/confirm.svelte";
import { count } from "./count";

// What each compared field is called; `weight` is in grams.
const fields: Record<string, string> = {
  tracking_id: "Tracking ID",
  courier: "Courier",
  shop: "Shop",
  province: "Province",
  city: "City",
  district: "District",
  weight: "Weight",
  total_quantity: "Total quantity",
  ship_by: "Ship by",
  product: "Product",
  variant: "Variant",
  sku: "SKU",
  quantity: "Quantity",
  items: "Items",
};

const value = (field: string, text: string | null) =>
  text === null ? "(empty)" : field === "weight" ? `${text} g` : text;

// "3 dates", "2 sort rules": what there is to fix, each part only when there is some.
const parts = (dates: number, rules: number) => [
  ...(dates > 0 ? [count(dates, "date", "dates")] : []),
  ...(rules > 0 ? [count(rules, "sort rule", "sort rules")] : []),
];

export const checkTexts = {
  title: "Check data",
  // The Settings row that opens the page.
  rowHint: "Reads each date's labels again: what differs, logos to name, values to look at.",
  open: "View",
  dates: "Dates",
  check: "Check",
  stop: "Stop",
  fix: "Fix",
  fixAll: "Fix all",
  dateHead: "Date",
  resultHead: "Result",
  // While the page reads the list of dates.
  readingDates: "Reading dates",
  // While **Check** goes through the dates.
  checkingOf: (done: number, all: number) => `Checking dates: ${done} of ${all}`,
  // How far the date being read is, its label PDFs counted over all its batches.
  reading: (pdf: number, pdfs: number, page: number, pages: number) =>
    `PDF ${pdf} of ${pdfs}, page ${page} of ${pages}`,
  checkingPage: (where: string) => `Checking, ${where}`,
  checking: "Checking",
  checkingDay: (day: string, where: string | null) => `Checking ${day}${where === null ? "" : `: ${where}`}`,
  stopped: "Stopped: not checked",

  // A date's result: its parts joined with a comma, and ▸ when it unfolds.
  matches: "Matches its labels",
  differ: (orders: number) => count(orders, "order differs", "orders differ"),
  noLabelOrder: "no label order",
  olderFormat: "older format",
  toName: (logos: number) => count(logos, "courier logo to name", "courier logos to name"),
  unfolds: " ▸",
  noBatch: "No batch",
  archived: "All PDFs deleted",
  changed: "Changed outside Packing: open the date",
  inputMissing: (file: string) => `Input PDF missing: ${file}`,
  // One field that differs, under its date: "580000000000000001 · Variant: Chrome,Yamah a → Chrome,Yamaha".
  difference: (order: string, field: string, saved: string | null, label: string | null) =>
    `${order} · ${fields[field] ?? field}: ${value(field, saved)} → ${value(field, label)}`,
  // A batch or a sort rule with no label order, and the order Fix writes in: "Batch 1 · Label
  // order: (none) → Orders of the same content High to low, then by Order content A to Z".
  batch: (batch: number) => `Batch ${batch}`,
  // A logo or tag the rules do not know: "Courier logo not known · 3 orders keep their courier".
  unknown: (kind: "logo" | "tag", orders: number) =>
    `${kind === "logo" ? "Courier logo" : "Instant tag"} not known · ${count(
      orders,
      "order keeps its courier",
      "orders keep their courier",
    )}`,
  // Asks about each of the date's logos and tags, as reading labels does.
  name: "Name",
  noOrder: (what: string, order: string) => `${what} · Label order: (none) → ${order}`,
  // An older format, which Fix writes as this version does.
  oldFormat: (schema: string) => `Older format (${schema}): Fix writes it as this version does`,
  problems: (problems: number) => count(problems, "value to look at", "values to look at"),
  // A saved value that does not make sense, under its date: "580000000000000001 · City: "Kota
  // Bandung " has stray spaces".
  problem: (order: string, kind: string, field: string | null, value: string | null) => {
    const what: Record<string, string> = {
      spaces: `${fields[field ?? ""] ?? field}: "${value}" has stray spaces`,
      unknown_courier: `Courier ${value} is not in the rules`,
      no_account: `Shop ${value} is in no account`,
      no_items: "No items",
      no_quantity: `${value}: quantity 0`,
      pages: `Pages ${value} are not in its input PDF`,
      no_weight: "Weight 0 g",
    };
    return `${order} · ${what[kind] ?? kind}`;
  },

  // The sort rules' section, over the dates, once checked.
  rulesHead: "Sort rules",
  rulesFine: "Each sort rule has its label order.",
  rulesWithout: (rules: number) =>
    `${count(rules, "rule has no label order and prints", "rules have no label order and print")} in the legacy order.`,
  ruleHead: "Rule",
  orderHead: "Label order",
  ruleOrder: (order: string) => `(none) → ${order}`,

  // The foot: what there is to fix.
  foot: (dates: number, rules: number) => `${parts(dates, rules).join(" and ")} to fix`,

  // **Fix** and **Fix all** ask first; `day` is the date when there is one.
  askFix: (dates: number, rules: number, day: string): Question => ({
    title: `Fix ${(dates === 1 ? [day, ...parts(0, rules)] : parts(dates, rules)).join(" and ")}?`,
    body: "Orders that differ are read again from their labels; a missing label order becomes the legacy order; an older format is written as this version does. Group PDFs, Sent marks and Printed ticks stay.",
    ok: "Fix",
  }),
  // The dialog while dates and the sort rules are fixed.
  fixing: (day: string, number: number, of: number) => `Fixing: ${day}, ${number} of ${of}`,
  fixingRules: "Fixing: the sort rules",
};
