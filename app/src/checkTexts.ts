// The texts of the Check data page (check-data.md): each date's labels read again and compared with
// its saved orders, and **Fix**; part of `texts` (`texts.check`).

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

export const checkTexts = {
  title: "Check data",
  // The Settings row that opens the page.
  rowHint: "Reads each date's labels again and shows where the saved orders differ.",
  open: "View",
  dates: "Dates",
  check: "Check",
  stop: "Stop",
  fix: "Fix",
  fixAll: "Fix all",
  dateHead: "Date",
  resultHead: "Result",
  // While the page reads the list of dates.
  reading: "Reading dates",
  // While **Check** goes through the dates.
  checkingOf: (done: number, all: number) => `Checking dates: ${done} of ${all}`,
  checkingPage: (page: number, pages: number) => `Checking, page ${page} of ${pages}`,
  checking: "Checking",

  // A date's result.
  matches: "Matches its labels",
  differ: (orders: number) => `${count(orders, "order differs", "orders differ")} ▸`,
  noBatch: "No batch",
  archived: "Archived",
  changed: "Changed outside Packing: open the date",
  inputMissing: (file: string) => `Label PDF missing: ${file}`,
  // One field that differs, under its date: "580000000000000001 · Variant: Chrome,Yamah a → Chrome,Yamaha".
  difference: (order: string, field: string, saved: string | null, label: string | null) =>
    `${order} · ${fields[field] ?? field}: ${value(field, saved)} → ${value(field, label)}`,

  // The foot: what differs in all.
  foot: (orders: number, dates: number) =>
    `${count(orders, "order", "orders")} on ${count(dates, "date", "dates")} ${
      orders === 1 ? "differs from its label" : "differ from their labels"
    }`,

  // **Fix** and **Fix all** ask first.
  askFix: (dates: number, day: string): Question => ({
    title: dates === 1 ? `Fix ${day}?` : `Fix ${dates} dates?`,
    body: "The orders are written again from their labels. Group PDFs, Sent marks and Printed ticks stay.",
    ok: "Fix",
  }),
  // The dialog while dates are fixed.
  fixing: (day: string, number: number, of: number) => `Fixing: ${day}, ${number} of ${of}`,
};
