// Typed wrappers around the Tauri commands for the Search screen. The Rust side sends snake_case
// fields; the interfaces here match it.

import { Channel, invoke } from "@tauri-apps/api/core";
import type { DateRange } from "../searchRange";
import type { Progress } from "./progress";

export type { Progress };

// One item of a saved order: the product name, its variation (empty for none), its quantity and the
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

// One saved order the filter matches.
export interface SearchRow {
  day: string;
  order_id: string;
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
  // `<batch>-<code>`.
  group: string;
  // The group's name in the batch's sort rule, `Sepatu`.
  group_name: string;
  // The group PDF's file name, for *Open*.
  file: string;
  // The pages the order fills in that group PDF, counted from 1.
  first_page: number;
  last_page: number;
  // The batch's last save, `09:12`.
  batch_time: string;
  // The input PDF it was read from, by the name it had when it was chosen, and its pages there.
  input: string;
  // The input's short hash, the one its stored file's name carries (`2 Input 01 3f1c0a9be2d4.pdf`).
  input_hash: string;
  input_first_page: number;
  input_last_page: number;
  // The reprints that printed it again, oldest first.
  reprints: ReprintMark[];
  // Its date is archived: it has no tick and no *Open*.
  archived: boolean;
  // A newer batch of its date saved the order again, its shipping changed: this copy has no tick.
  saved_again: number | null;
  // Its group PDF is not in the date folder (Archive's *Output PDFs only*): *Open* shows its label
  // PDF, `stored_input`, at its first page there.
  opens_input: boolean;
  stored_input: string;
}

// A reprint that printed an order again.
export interface ReprintMark {
  // The date the reprint was made on.
  day: string;
  number: number;
}

// How far a page has come: the dates read of all, and the orders it adds to the list.
export interface SearchNews {
  done: number;
  all: number;
  rows: SearchRow[];
}

// Where a search stands after a page.
export interface SearchPage {
  // The orders found so far, the ones a tick can take among them, and their batches.
  found: number;
  tickable: number;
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

// **Cancel**: the running search, export or reprint stops.
export const cancelSearch = (): Promise<void> => invoke("search_cancel");

// Search closed: the back end drops its search.
export const closeSearch = (): Promise<void> => invoke("search_close");

// One ticked row: the order and the date it was saved on.
export interface ReprintChoice {
  day: string;
  order_id: string;
}

// The orders a reprint prints: the ones ticked, or under **Select all** every order the search finds
// that a tick can take, but the ones unticked.
export type Selection = { kind: "orders"; orders: ReprintChoice[] } | { kind: "all"; except: ReprintChoice[] };

// How many orders **Select all** takes, and how many of them were printed again before.
export interface SelectionCount {
  orders: number;
  reprinted_before: number;
}

// **Select all**'s count before a reprint; `onProgress` is told each date read.
export const searchSelection = (
  except: ReprintChoice[],
  onProgress: (progress: Progress) => void,
): Promise<SelectionCount> => invoke("search_selection", { except, progress: channel(onProgress) });

export interface ReprintMade {
  number: number;
  // The date it was written into: today's.
  day: string;
  file: string;
  orders: number;
}

// What **Reprint** did: the file written into today, or the verifier's findings (nothing kept).
export interface ReprintResult {
  made: ReprintMade | null;
  errors: string[];
}

// **Export**: every order the search finds, written into `path`; `onProgress` is told each date.
export const exportCsv = (path: string, onProgress: (progress: Progress) => void): Promise<void> =>
  invoke("search_export", { path, progress: channel(onProgress) });

export const reprint = (selection: Selection, onProgress: (progress: Progress) => void): Promise<ReprintResult> =>
  invoke("reprint", { selection, progress: channel(onProgress) });

// An order of a reprint: the newest live order of that ID on the reprint's date or before; `null`
// once no live batch holds it (its batch was reverted since).
export interface ReprintedOrder {
  order_id: string;
  found: SearchRow | null;
}

export interface ReprintedOrders {
  orders: ReprintedOrder[];
}

// The orders of reprint `number` of `day`, for the Day screen's *Orders ▸*.
export const reprintedOrders = (day: string, number: number): Promise<ReprintedOrders> =>
  invoke("reprint_orders_of", { day, number });
