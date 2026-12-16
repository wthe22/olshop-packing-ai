// Typed wrappers around the Tauri commands of the Parse rules page: every part of `parser.toml`,
// its lists written whole, and logos forgotten. The Rust side sends snake_case fields; the types
// here match it.

import { invoke } from "@tauri-apps/api/core";
import type { Courier } from "./couriers";

// A caption and the form of the ID printed after it.
export interface Captioned {
  caption: string;
  form: string;
}

export interface ParseRules {
  couriers: Courier[];
  // How many images were answered *Not a courier*.
  not_couriers: number;
  // The Order ID forms a token fits anywhere on the page.
  order_id_forms: string[];
  order_id_captioned: Captioned[];
  // The captions the ship-by date is printed after.
  ship_by: string[];
  // The words that make a page the shop's packing list.
  packing_list: string[];
}

// A list as a list form leaves it, whole.
export type ListEdit =
  | { kind: "order_id_forms"; entries: string[] }
  | { kind: "order_id_captioned"; entries: Captioned[] }
  | { kind: "ship_by"; entries: string[] }
  | { kind: "packing_list"; entries: string[] };

export type ListKind = ListEdit["kind"];

export const parseRules = (): Promise<ParseRules> => invoke("parse_rules");

export const writeList = (edit: ListEdit): Promise<ParseRules> => invoke("parse_list_write", { edit });

export const forgetNotCouriers = (): Promise<ParseRules> => invoke("not_couriers_forget");

export const forgetLogos = (code: string): Promise<ParseRules> => invoke("courier_forget_logos", { code });

export const deleteCourier = (code: string): Promise<ParseRules> => invoke("courier_delete", { code });
