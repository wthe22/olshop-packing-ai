// Typed wrappers around the Tauri commands of the Parse rules page: every part of `parser.toml`,
// the label profiles, the lists written whole, and the images that are not couriers forgotten. The
// Rust side sends snake_case fields; the types here match it.

import { invoke } from "@tauri-apps/api/core";
import type { Courier } from "./couriers";

// How an ID is read: an empty caption reads it anywhere on the label. `origin` is its place in the
// list as read, sent back so what the owner did not change stays as written; null for a new row.
export interface IdRule {
  origin: number | null;
  caption: string;
  pattern: string;
  description: string;
}

// A ship-by rule: the caption and the strptime format of the date printed after it.
export interface ShipByRule {
  origin: number | null;
  caption: string;
  format: string;
  description: string;
}

// A logo of a label profile, by the hash the program knows it by, with the owner's description.
export interface Logo {
  hash: string;
  description: string;
}

// One label layout of a courier: what names the courier on a label.
export interface Profile {
  name: string;
  courier_code: string;
  // False: read as if it were not written.
  enabled: boolean;
  logos: Logo[];
  tracking_ids: IdRule[];
  keywords: string[];
}

export interface ParseRules {
  couriers: Courier[];
  profiles: Profile[];
  // How many images were answered *Not a courier*.
  not_couriers: number;
  // How the Order ID is read, in order.
  order_ids: IdRule[];
  ship_by: ShipByRule[];
  // The headings that make a page the shop's packing list.
  packing_list: string[];
}

// A list as a list form leaves it, whole.
export type ListEdit =
  | { kind: "order_id"; entries: IdRule[] }
  | { kind: "ship_by"; entries: ShipByRule[] }
  | { kind: "packing_list"; entries: string[] };

export type ListKind = ListEdit["kind"];

export const parseRules = (): Promise<ParseRules> => invoke("parse_rules");

export const writeList = (edit: ListEdit): Promise<ParseRules> => invoke("parse_list_write", { edit });

export const forgetNotCouriers = (): Promise<ParseRules> => invoke("not_couriers_forget");

export const addProfile = (edit: Profile): Promise<ParseRules> => invoke("profile_add", { edit });

// The profile `name` as its form leaves it; a logo left out is forgotten.
export const changeProfile = (name: string, edit: Profile): Promise<ParseRules> =>
  invoke("profile_change", { name, edit });

export const deleteProfile = (name: string): Promise<ParseRules> => invoke("profile_delete", { name });

// The names of the profiles that are on, which the logo prompt offers.
export const profilesOn = (rules: ParseRules): string[] =>
  rules.profiles.filter((profile) => profile.enabled).map((profile) => profile.name);
