// Typed wrappers around the Tauri commands for the Search screen. The Rust side sends snake_case
// fields; the interfaces here match it.

import { Channel, invoke } from "@tauri-apps/api/core";
import type { DateRange } from "../searchRange";
import type { Progress } from "./progress";

export type { Progress };

// One item of a saved order: the product name, its variant (empty for none), its quantity and the
// Seller SKU the slip prints for it.
export interface SearchItem {
  name: string;
  variant: string;
  quantity: number;
  sku: string | null;
}

// The receiver's province, city and district as the label prints them; `null` where it prints none.
export interface SearchArea {
  province: string | null;
  city: string | null;
  district: string | null;
}

// The parcel's weight as the label prints it: its grams, or none printed.
export type SearchWeight = { grams: number } | "not_printed";

// Where a saved order is printed, and what its page's link and *Open* show.
export interface PrintedAt {
  day: string;
  // Its batch's last save, `09:12`.
  batch_time: string;
  // `<batch>-<code>`.
  group: string;
  // The group's name in the batch's sort rule, `Sepatu`.
  group_name: string;
  // The group PDF's file name, for *Open*.
  file: string;
  // The pages the order fills in that group PDF, counted from 1.
  first_page: number;
  last_page: number;
  // Its date is archived: it has no *Open*.
  archived: boolean;
  // Its group PDF is not in the date folder (Archive's *Output PDFs only*): *Open* shows its label
  // PDF, `stored_input`, at its first page there.
  opens_input: boolean;
  stored_input: string;
  input_first_page: number;
}

// The file and the page *Open* shows.
export const printedPage = (at: PrintedAt): [string, number] =>
  at.opens_input ? [at.stored_input, at.input_first_page] : [at.file, at.first_page];

// One saved order the filter matches.
export interface SearchRow extends PrintedAt {
  order_id: string;
  // The other orders of its label; none but on the rare label of two orders.
  other_order_ids: string[];
  // `null` when the label printed none.
  tracking_id: string | null;
  // The account the order was saved under, and the listed shop its label shows; `null` when the
  // label printed no sender.
  account: string;
  shop: string | null;
  // The courier's name; `null` when no courier was named.
  courier: string | null;
  items: SearchItem[];
  // The date the slip says to ship by; `null` when it prints none.
  ship_by: string | null;
  // The `Qty Total` the slip prints; `null` on the Shopee-style slip.
  total_quantity: number | null;
  area: SearchArea;
  weight: SearchWeight;
  batch: number;
  // The input PDF it was read from, by the name it had when it was chosen, and the last of its
  // pages there.
  input: string;
  // The input's short hash, the one its stored file's name carries (`2 Input 01 3f1c0a9be2d4.pdf`).
  input_hash: string;
  input_last_page: number;
  // A newer batch of its date saved the order again, its shipping changed: that batch, marked on
  // this older copy.
  saved_again: number | null;
}

// How far a page has come: the dates read of all, and the orders it adds to the list.
export interface SearchNews {
  done: number;
  all: number;
  rows: SearchRow[];
}

// Where a search stands after a page.
export interface SearchPage {
  // The orders found so far, and their batches.
  found: number;
  batches: number;
  // Every date is read: `found` is the whole result.
  finished: boolean;
  // More orders come as the list is scrolled.
  more: boolean;
}

function channel<T>(onMessage: (message: T) => void): Channel<T> {
  const made = new Channel<T>();
  made.onmessage = onMessage;
  return made;
}

// A new search of the orders the filter matches on the dates of `range`, both ends included; `null`
// searches every date. The rows of its first page come on `onNews` as each date is read.
export const searchOrders = (
  filter: string,
  range: DateRange | null,
  newestFirst: boolean,
  onNews: (news: SearchNews) => void,
): Promise<SearchPage> => invoke("search_orders", { filter, range, newestFirst, news: channel(onNews) });

// The next page of the search shown.
export const searchMore = (onNews: (news: SearchNews) => void): Promise<SearchPage> =>
  invoke("search_more", { news: channel(onNews) });

// **Cancel**: the running search or export stops.
export const cancelSearch = (): Promise<void> => invoke("search_cancel");

// Search closed: the back end drops its search.
export const closeSearch = (): Promise<void> => invoke("search_close");

// **Export**: every order the search finds, written into `path`; `onProgress` is told each date.
export const exportCsv = (path: string, onProgress: (progress: Progress) => void): Promise<void> =>
  invoke("search_export", { path, progress: channel(onProgress) });
