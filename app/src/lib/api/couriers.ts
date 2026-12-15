// Typed wrappers around the Tauri commands of the couriers of `parser.toml`: Settings' Couriers
// group and the logo prompt's *New courier*. The Rust side sends snake_case fields; the types here
// match it.

import { invoke } from "@tauri-apps/api/core";

// A courier of `parser.toml`, in file order.
export interface Courier {
  code: string;
  name: string;
  // Its tracking-ID form, a regex the whole tracking ID fits; null when it has none.
  tracking_id: string | null;
  // The caption its instant label's tracking ID is read after, as written; null when it has none.
  tracking_caption: string | null;
}

// A courier as the owner types it; `tracking_id` null: no form.
export interface CourierEdit {
  name: string;
  tracking_id: string | null;
}

export const couriersList = (): Promise<Courier[]> => invoke("couriers_list");

// A courier added after the others; the couriers as written come back.
export const addCourier = (edit: CourierEdit): Promise<Courier[]> =>
  invoke("courier_add", { name: edit.name, trackingId: edit.tracking_id });

// The courier `code` renamed and given its form (null: taken out).
export const changeCourier = (code: string, edit: CourierEdit): Promise<Courier[]> =>
  invoke("courier_change", { code, name: edit.name, trackingId: edit.tracking_id });
