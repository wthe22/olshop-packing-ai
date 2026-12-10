// Typed wrappers around the Tauri command of the Check data page (check-data.md). The Rust side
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

// What checking a date found.
export type DateCheck =
  | { kind: "read"; differences: Difference[] }
  | { kind: "no_batch" }
  | { kind: "archived" }
  | { kind: "changed" }
  | { kind: "input_missing"; file: string };

// The date's labels read again and compared with its saved orders; nothing is written. Its steps
// come as the `read-again-step` event (`onReadAgainStep`).
export const checkDate = (day: string): Promise<DateCheck> => invoke("check_date", { day });
