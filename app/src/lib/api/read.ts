// What a read found, and the questions a problem's Fix asks: the back end's `ReportView` and
// `QuestionsView`, and the commands that answer them. Each answer returns the read as it now is; the
// screen keeps showing the read until *Read labels*. A skip is the screen's own: nothing is sent for it.

import { invoke } from "@tauri-apps/api/core";
import type { ReadResult } from "./batch";

// The kinds the summary counts, in the order it shows them: the problems (each has a Fix), then the
// warnings.
export type SummaryKind =
  | "unknown_logo"
  | "no_order_id"
  | "courier_unknown"
  | "no_tracking_id"
  | "no_account"
  | "differs"
  | "not_read"
  | "packing_list"
  | "unknown_page"
  | "no_area"
  | "no_ship_by"
  | "typed"
  | "no_slip"
  | "split"
  | "total_differs"
  | "repeats"
  | "saved_earlier"
  | "same_orders";

// One line of the summary: pages for `no_order_id`, `not_read` and `packing_list`, files for
// `same_orders`, orders otherwise; `batches` names the saved batches of `saved_earlier`.
export interface SummaryLine {
  kind: SummaryKind;
  count: number;
  batches: number[];
}

// Why a page is in no order.
export type PageReason = "packing_list" | "not_a_label" | "no_order_id" | "other_order";

// One thing wrong with a run of pages or an order.
export type What =
  | { kind: "not_read"; reason: PageReason }
  | {
      kind:
        | "no_tracking_id"
        | "courier_unknown"
        | "unknown_logo"
        | "no_account"
        | "differs"
        | "no_slip"
        | "split"
        | "no_area"
        | "no_ship_by"
        | "repeat";
    }
  // A page kept with the order that shows no label and no items.
  | { kind: "unknown_page"; page: number }
  // The clues name different couriers: the logo's, and those whose form the tracking ID fits.
  // The couriers the logos name, two when they disagree, and those the tracking ID's form fits.
  | { kind: "courier_doubt"; logos: string[]; forms: string[] }
  | { kind: "typed"; field: "order_id" | "tracking_id" | "courier" }
  | { kind: "total_differs"; printed: number; sum: number }
  | { kind: "saved_in"; batch: number };

// A run of pages left out (no `order_id`), or an order: its first and last page, from 1.
export interface ReportRow {
  pages: [number, number];
  order_id: string | null;
  what: What[];
}

// A file read, with its rows in page order. `same_orders_as`: the other files read holding the
// same orders, by name; `used_in`: the saved batches holding every order of it.
export interface FileReport {
  path: string;
  name: string;
  same_orders_as: string[];
  used_in: number[];
  rows: ReportRow[];
}

export interface ReportView {
  summary: SummaryLine[];
  files: FileReport[];
}

// A page of a file read: the file's place in reading order (from 0), the page from 1.
export interface PageAt {
  input: number;
  page: number;
}

// A run of pages that names no Order ID, asked about at its first page.
export interface OrderIdQuestion {
  at: PageAt;
  file: string;
  last: number;
  // The token of the page most like an Order ID, for a form.
  guess: string | null;
}

// The courier a label names, with its tracking-ID form as written.
export interface CourierRef {
  code: string;
  name: string;
  form: string | null;
  // The label profile the form is saved in, and whether saving it makes that profile.
  profile: string;
  new_profile: boolean;
}

export interface TrackingIdQuestion {
  order_id: string;
  at: PageAt;
  file: string;
  courier: CourierRef | null;
  guess: string | null;
}

// The orders whose clues say the same and name no courier.
export interface CourierQuestion {
  key: string;
  // The couriers the logos name, two when they disagree.
  logos: string[];
  forms: string[];
  order_ids: string[];
  at: PageAt;
  file: string;
  tracking_id: string | null;
}

export interface QuestionsView {
  order_ids: OrderIdQuestion[];
  tracking_ids: TrackingIdQuestion[];
  couriers: CourierQuestion[];
}

// The Order ID typed for the page `at`: for this batch only.
export const giveOrderId = (at: PageAt, orderId: string): Promise<ReadResult> =>
  invoke("give_order_id", { at, orderId });
// An Order ID form, written into the parse rules; with a caption it must read one on the page `at`.
export const addOrderIdForm = (at: PageAt, caption: string, form: string): Promise<ReadResult> =>
  invoke("add_order_id_form", { at, caption, form });
// The tracking ID typed for an order: for this batch only.
export const giveTrackingId = (orderId: string, trackingId: string): Promise<ReadResult> =>
  invoke("give_tracking_id", { orderId, trackingId });
// A courier for these orders: for this batch only.
export const giveCourier = (orderIds: string[], courier: string): Promise<ReadResult> =>
  invoke("give_courier", { orderIds, courier });
// The draft read again with the rules as they now are, after a courier's form was set.
export const readDraftAgain = (): Promise<ReadResult> => invoke("read_draft_again");
// A question's label page as a PNG data URL; `null` when it cannot be drawn.
export const questionPage = (at: PageAt): Promise<string | null> => invoke("question_page", { at });

// The orders a question asks about, for *Try disabled*: those whose label carries an unseen logo, or
// those listed.
export type AskedOrders = { kind: "logo"; hash: string } | { kind: "orders"; order_ids: string[] };

// A label profile that is off which names some of the orders asked about.
export interface DisabledFit {
  courier: string;
  courier_name: string;
  name: string;
  // How many of the orders asked it names, of how many.
  orders: number;
  asked: number;
  // The tracking ID it reads, when one order was asked and it has none.
  tracking_id: string | null;
}

export const tryDisabled = (asked: AskedOrders): Promise<DisabledFit[]> => invoke("try_disabled", { asked });

// What the profile reads, given to the orders asked for this batch only; an unseen logo asked about
// is passed over.
export const useDisabled = (asked: AskedOrders, courier: string, name: string): Promise<ReadResult> =>
  invoke("use_disabled", { asked, courier, name });

// The profile switched on in the parse rules; the batch read again with it.
export const enableDisabled = (courier: string, name: string): Promise<ReadResult> =>
  invoke("enable_disabled", { courier, name });
