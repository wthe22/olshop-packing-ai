// Typed wrappers around the Tauri commands of the Check data page (check-data.md). The Rust side
// sends snake_case fields; the types here match it.

import { invoke } from "@tauri-apps/api/core";
import type { LogoAnswer } from "./batch";

// One field of a saved order that its label, read again, gives otherwise; `null`: empty.
export interface Difference {
  batch: number;
  order_id: string;
  field: string;
  saved: string | null;
  label: string | null;
}

// A courier logo the rules do not know, met reading a date again: its orders keep
// their courier until it is named. The pictures are PNG data URLs; null when not drawn.
export interface Unknown {
  // The logo's hash.
  key: string;
  pages: number;
  orders: number;
  picture: string | null;
  page: string | null;
  // The token of its page most like a tracking ID; null: none.
  tracking_id: string | null;
}

// A page that reads otherwise than it was saved; it stays as saved. `order`: the page reads as
// order `order_id` now, printed with order `with` (null: in no group PDF). `no_order`: the saved
// order `order_id` reads as `reads` now, `with` the order it is part or a copy of.
export interface PageRead {
  batch: number;
  file: string;
  page: number;
  kind: "order" | "no_order";
  order_id: string;
  reads: "packing_list" | "not_a_label" | "no_order_id" | "other_order" | "part_of" | "copy_of" | "nothing" | null;
  with: string | null;
}

// What reading a date's labels again found.
export type Found =
  | { kind: "read"; differences: Difference[]; unknown: Unknown[]; pages: PageRead[] }
  | { kind: "stopped" }
  | { kind: "no_batch" }
  | { kind: "archived" }
  | { kind: "changed" }
  | { kind: "input_missing"; file: string }
  | { kind: "not_read"; why: string };

// What checking a date found, and its batches saved with no label order (before v0.10), which
// print in the legacy order until **Fix** writes it in.
// A saved value that opens but does not make sense; `value` is the text, code, shop, product or
// pages it is about.
export interface Problem {
  batch: number;
  order_id: string;
  kind: "spaces" | "unknown_courier" | "no_account" | "no_items" | "no_quantity" | "pages" | "no_weight";
  field: string | null;
  value: string | null;
}

// `old_format`: the older schema the date's day.toml names, which **Fix** migrates.
export type DateCheck = Found & { no_label_order: number[]; problems: Problem[]; old_format: string | null };

// The date's labels read again and compared with its saved orders; nothing is written. Its steps
// come as the `read-again-step` event (`onReadAgainStep`).
export const checkDate = (day: string): Promise<DateCheck> => invoke("check_date", { day });

// **Fix** of a date's label orders: the legacy order written into each batch saved with none.
export const writeLabelOrders = (day: string): Promise<void> => invoke("write_label_orders", { day });

// **Fix** of a date of an older format: its files written as this version writes them.
export const migrateDay = (day: string): Promise<void> => invoke("migrate_day", { day });

// **Name**: the owner's answer about a logo, written into `parser.toml`.
export const answerCheckLogo = (hash: string, answer: LogoAnswer): Promise<void> =>
  invoke("answer_check_logo", { hash, answer });

// The sort rules `config.toml` holds no label order for, and their **Fix**.
export const rulesWithoutLabelOrder = (): Promise<string[]> => invoke("rules_without_label_order");
export const writeRuleOrders = (): Promise<void> => invoke("write_rule_orders");
