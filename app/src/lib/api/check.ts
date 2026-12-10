// Typed wrappers around the Tauri commands of the Check data page (check-data.md). The Rust side
// sends snake_case fields; the types here match it.

import { invoke } from "@tauri-apps/api/core";

// One field of a saved order that its label, read again, gives otherwise; `null`: empty.
export interface Difference {
  batch: number;
  order_id: string;
  field: string;
  saved: string | null;
  label: string | null;
}

// What reading a date's labels again found.
export type Found =
  | { kind: "read"; differences: Difference[] }
  | { kind: "no_batch" }
  | { kind: "archived" }
  | { kind: "changed" }
  | { kind: "input_missing"; file: string }
  | { kind: "not_read"; why: string };

// What checking a date found, and its batches saved with no label order (before v0.10), which
// print in the legacy order until **Fix** writes it in.
export type DateCheck = Found & { no_label_order: number[] };

// The date's labels read again and compared with its saved orders; nothing is written. Its steps
// come as the `read-again-step` event (`onReadAgainStep`).
export const checkDate = (day: string): Promise<DateCheck> => invoke("check_date", { day });

// **Fix** of a date's label orders: the legacy order written into each batch saved with none.
export const writeLabelOrders = (day: string): Promise<void> => invoke("write_label_orders", { day });

// The sort rules `config.toml` holds no label order for, and their **Fix**.
export const rulesWithoutLabelOrder = (): Promise<string[]> => invoke("rules_without_label_order");
export const writeRuleOrders = (): Promise<void> => invoke("write_rule_orders");
