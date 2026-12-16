// Typed wrappers around the Tauri commands of the couriers of `parser.toml`: the Parse rules page's
// courier form, the logo prompt's *New courier* and a read's tracking-ID question. The Rust side
// sends snake_case fields; the types here match it.

import { invoke } from "@tauri-apps/api/core";

// A courier of `parser.toml`, in file order.
export interface Courier {
  code: string;
  name: string;
  // Its tracking-ID form, a regex the whole tracking ID fits; null when it has none.
  tracking_id: string | null;
  // The caption its tracking ID is read after, as written; null when it has none.
  tracking_caption: string | null;
  // The words the label prints that name it.
  text: string[];
  // How many logos name it.
  logos: number;
  // The sort rule that picks it, so it cannot be deleted; null when no rule does.
  picked_by: string | null;
}

// A courier as the owner types it; `tracking_id` and `tracking_caption` null: none.
export interface CourierEdit {
  name: string;
  tracking_id: string | null;
  tracking_caption: string | null;
  text: string[];
}

// A courier added after the others; the couriers as written come back.
export const addCourier = (edit: CourierEdit): Promise<Courier[]> => invoke("courier_add", { edit });

// The courier `code` as the courier form leaves it.
export const changeCourier = (code: string, edit: CourierEdit): Promise<Courier[]> =>
  invoke("courier_change", { code, edit });

// A read's tracking-ID question: the courier `code` given a form; its name, caption and words stay.
export const setCourierForm = (code: string, form: string): Promise<Courier[]> =>
  invoke("courier_form", { code, trackingId: form });
