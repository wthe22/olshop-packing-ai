// Typed wrappers around the Tauri commands of the couriers of `parser.toml`: the Parse rules page's
// courier rows, the logo prompt's and the questions' *New courier* and a read's tracking-ID question.
// The Rust side sends snake_case fields; the types here match it.

import { invoke } from "@tauri-apps/api/core";
import type { ParseRules } from "./parseRules";

// A courier of `parser.toml`, in file order: what orders show.
export interface Courier {
  code: string;
  name: string;
  // The sort rule that picks it, so it cannot be deleted; null when no rule does.
  picked_by: string | null;
}

// A new courier as the owner types it: its ID, its name and the pattern its tracking ID fits, null
// for none. A label profile named Default reading that pattern is made with it.
export interface NewCourier {
  code: string;
  name: string;
  tracking_id: string | null;
}

// A courier added after the others, with its label profile when a pattern came with it; the rules
// as written come back.
export const addCourier = (edit: NewCourier): Promise<ParseRules> => invoke("courier_add", { edit });

// The courier `code` given another name; its code stays.
export const renameCourier = (code: string, name: string): Promise<ParseRules> =>
  invoke("courier_rename", { code, name });

// The courier `code` taken out with its label profiles.
export const deleteCourier = (code: string): Promise<ParseRules> => invoke("courier_delete", { code });

// A read's tracking-ID question: the courier's first label profile reads its tracking ID by `form`
// after `caption`; with a caption it must read one on the label of the order asked about, `orderId`.
export const setCourierForm = (code: string, caption: string, form: string, orderId: string): Promise<ParseRules> =>
  invoke("courier_form", { code, caption, trackingId: form, orderId });
