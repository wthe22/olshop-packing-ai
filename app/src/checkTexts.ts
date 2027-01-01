// The texts of the Check data page (check-data.md): each date's labels read again and compared with
// its saved orders, and **Fix**; part of `texts` (`texts.check`).

import type { PageRead } from "./lib/api/check";
import type { Question } from "./lib/confirm.svelte";
import { count } from "./count";

// What each compared field is called; `weight` is in grams.
const fields: Record<string, string> = {
  order_id: "Order ID",
  other_order_ids: "Other Order IDs",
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

// What a saved order's page reads as now.
const reads = (page: PageRead): string => {
  const now: Record<string, string> = {
    packing_list: "a packing list",
    no_order_id: "a label with no Order ID",
    other_order: "a page of another order",
    part_of: `part of order ${page.with}`,
    copy_of: `a left-out copy of order ${page.with}`,
  };
  const as = now[page.reads ?? ""];
  if (as !== undefined) return `now reads as ${as}`;
  return page.reads === "not_a_label" ? "no longer reads as a label" : "no longer reads as an order";
};

// "3-9" as the back end says it: "Pages 3–9 are not", or "Page 9 is not".
const notInPdf = (range: string) => {
  const [first, last] = range.split("-");
  return first === last ? `Page ${first} is not` : `Pages ${first}–${last} are not`;
};

export const checkTexts = {
  title: "Check data",
  // The Settings row that opens the page.
  rowHint: "Compares the saved orders with their labels.",
  open: "View",
  dates: "Dates",
  // A date's row checks that date; the head checks every date, carrying on after **Stop**.
  check: "Check",
  checkAll: "Check all",
  stop: "Stop",
  // The tooltip of the grey **Check all** when no date is saved, and of the date's buttons during a check.
  noDates: "There are no saved dates yet",
  notWhileChecking: "Not available while checking",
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

  // A date's result: its parts joined with a comma; one that unfolds opens with ▸.
  matches: "No differences",
  differ: (orders: number) => count(orders, "order differs", "orders differ"),
  olderFormat: "data in an older format",
  toName: (logos: number) => count(logos, "unknown courier logo", "unknown courier logos"),
  // Logos named on this page since the date was checked: its result is as it was, nothing read again.
  named: (logos: number) => `${count(logos, "courier logo named", "courier logos named")}: check again`,
  pagesRead: (pages: number) => count(pages, "page reads differently now", "pages read differently now"),
  noBatch: "No batch",
  archived: "All PDFs deleted",
  changed: (files: string[]) =>
    `Changed outside the app: ${files.join(", ")}.`,
  // Not while the page itself asks about the date.
  openDate: "Open this date on the Day screen to see what is wrong.",
  inputMissing: (file: string) => `Input PDF missing: ${file}`,
  // One field that differs, under its date: "580000000000000001 · Variant: Chrome,Yamah a → Chrome,Yamaha".
  difference: (order: string, field: string, saved: string | null, label: string | null) =>
    `${order} · ${fields[field] ?? field}: ${value(field, saved)} → ${value(field, label)}`,
  // A page that reads otherwise than it was saved, which stays as saved: "labels_1.pdf, page 9 ·
  // Now reads as order 580000000000000005, in no output PDF", "580000000000000003 · Its page now reads
  // as a packing list".
  page: (page: PageRead) =>
    page.kind === "order"
      ? `${page.file}, page ${page.page} · Now reads as order ${page.order_id}, ${
          page.with === null ? "in no output PDF" : `printed with order ${page.with}`
        }`
      : `${page.order_id} · Its page ${reads(page)}`,
  // A logo the rules do not know: "Unknown courier logo · 3 orders keep their saved courier".
  unknown: (orders: number) =>
    `Unknown courier logo · ${count(
      orders,
      "order keeps its saved courier",
      "orders keep their saved courier",
    )}`,
  // Asks about each of the date's logos, as reading labels does.
  name: "Name",
  // An older format, which Fix updates.
  oldFormat: (schema: string) => `Saved in format ${schema}. Fix updates it.`,
  problems: (problems: number) => count(problems, "warning", "warnings"),
  // A saved value that does not make sense, under its date: "580000000000000001 · City: "Kota
  // Bandung " has extra spaces".
  problem: (order: string, kind: string, field: string | null, value: string | null) => {
    const what: Record<string, string> = {
      spaces: `${fields[field ?? ""] ?? field}: "${value}" has extra spaces`,
      unknown_courier: `Courier ${value} is not in the parse rules`,
      no_account: `Shop ${value} is in no account`,
      no_items: "No items",
      no_quantity: `${value}: quantity 0`,
      pages: `${notInPdf(value ?? "")} in the input PDF`,
      no_weight: "Weight 0 g",
    };
    return `${order} · ${what[kind] ?? kind}`;
  },

  // The foot: what there is to fix.
  foot: (dates: number) => `${count(dates, "date", "dates")} to fix`,

  // **Fix** and **Fix all** ask first; `day` is the date when there is one.
  askFix: (dates: number, day: string): Question => ({
    title: `Fix ${dates === 1 ? day : count(dates, "date", "dates")}?`,
    body: "PDF info will be updated. Output PDFs will stay the same. Note: This may also break existing info.",
    ok: "Fix",
  }),
  // The dialog while dates are fixed.
  fixing: (day: string, number: number, of: number) => `Fixing: ${day}, ${number} of ${of}`,
  // The files a **Fix** wrote do not read: nothing was kept.
  fixFailed: (errors: string[]) => `Not fixed, and nothing was changed. ${errors.join(" ")}`,
};
