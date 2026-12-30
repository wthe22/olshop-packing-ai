// Typed wrappers around the Tauri commands of the Check data page (check-data.md). The Rust side
// sends snake_case fields; the types here match it.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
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

// What reading a date's labels again found; a date of an older format is `read` with nothing, its
// labels not read before **Fix** migrates it.
export type Found =
  | { kind: "read"; differences: Difference[]; unknown: Unknown[]; pages: PageRead[] }
  | { kind: "stopped" }
  | { kind: "no_batch" }
  | { kind: "archived" }
  // The files changed outside the app, or gone.
  | { kind: "changed"; files: string[] }
  | { kind: "input_missing"; file: string }
  | { kind: "not_read"; why: string };

// A saved value that opens but does not make sense; `value` is the text, code, shop, product or
// pages it is about.
export interface Problem {
  batch: number;
  order_id: string;
  kind: "spaces" | "unknown_courier" | "no_account" | "no_items" | "no_quantity" | "pages" | "no_weight";
  field: string | null;
  value: string | null;
}

// What checking a date found. `old_format`: the older schema the date's day.toml names, which
// **Fix** migrates.
export type DateCheck = Found & { problems: Problem[]; old_format: string | null };

// The date's labels read again and compared with its saved orders; nothing is written. Its steps
// come as the `check-step` event (`onCheckStep`).
export const checkDate = (day: string): Promise<DateCheck> => invoke("check_date", { day });

// **Stop**, or the page closed: the date being read ends at the next page.
export const cancelCheck = (): Promise<void> => invoke("cancel_check");

// What **Fix** of a date did: the values its labels give written, or why the files written do not
// read (nothing kept).
export interface FixResult {
  written: boolean;
  errors: string[];
}

// **Fix** of a date whose orders differ from its labels: read again, the values found written.
export const fixDate = (day: string): Promise<FixResult> => invoke("fix_date", { day });

// **Fix** of a date of an older format: its files written as this version writes them, what they
// never held read from its stored input PDFs.
export const migrateDay = (day: string): Promise<string[]> => invoke("migrate_day", { day });

// How far a check or a **Fix** is (the `check-step` event): the input PDF being read, counted over
// the whole date, and its page; each from 1.
export interface CheckStep {
  pdf: number;
  pdfs: number;
  page: number;
  pages: number;
}

export const onCheckStep = (handler: (step: CheckStep) => void): Promise<UnlistenFn> =>
  listen<CheckStep>("check-step", (event) => handler(event.payload));

// **Name**: the owner's answer about a logo, written into `parser.toml`.
export const answerCheckLogo = (hash: string, answer: LogoAnswer): Promise<void> =>
  invoke("answer_check_logo", { hash, answer });

