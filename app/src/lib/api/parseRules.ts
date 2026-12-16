// Typed wrappers around the Tauri commands of the Parse rules page: every part of `parser.toml`,
// the label profiles, the lists written whole, and the images that are not couriers forgotten. The
// Rust side sends snake_case fields; the types here match it.

import { invoke } from "@tauri-apps/api/core";
import type { ProfileOn } from "./batch";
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

// The profile `name` of the courier `courier` (its code) as its form leaves it; a logo left out is
// forgotten. A name is unique among its courier's profiles only.
export const changeProfile = (courier: string, name: string, edit: Profile): Promise<ParseRules> =>
  invoke("profile_change", { courier, name, edit });

export const deleteProfile = (courier: string, name: string): Promise<ParseRules> =>
  invoke("profile_delete", { courier, name });

// The name a courier's first profile gets, and every profile of a new courier.
export const DEFAULT_PROFILE = "Default";

// Profile names as the owner sees them: A–Z, case ignored, numbers in number order. Only what is
// shown: `parser.toml` keeps its order, which reading labels follows.
export const byName = (a: { name: string }, b: { name: string }): number =>
  a.name.localeCompare(b.name, undefined, { sensitivity: "base", numeric: true });

// A courier's label profiles, A–Z.
export const courierProfiles = (rules: ParseRules, code: string): Profile[] =>
  rules.profiles.filter((profile) => profile.courier_code === code).sort(byName);

// Profiles of several couriers: each courier's together, the couriers in the order they first come,
// each courier's A–Z.
export function byCourier<T extends { name: string }>(list: T[], courierOf: (item: T) => string): T[] {
  const order = [...new Set(list.map(courierOf))];
  return [...list].sort((a, b) => order.indexOf(courierOf(a)) - order.indexOf(courierOf(b)) || byName(a, b));
}

// The profiles that are on, which the logo prompt offers, in file order.
export const profilesOn = (rules: ParseRules): ProfileOn[] =>
  rules.profiles
    .filter((profile) => profile.enabled)
    .map((profile) => ({
      courier: profile.courier_code,
      courier_name: rules.couriers.find((courier) => courier.code === profile.courier_code)?.name ?? profile.courier_code,
      name: profile.name,
    }));

// The profile *New courier* made with the courier named `name`, as a logo answer names it.
export function newCourierProfile(rules: ParseRules, name: string): { courier: string; name: string } {
  const wanted = name.trim().toLowerCase();
  const courier = rules.couriers.find((one) => one.name.trim().toLowerCase() === wanted)?.code ?? "";
  const profile = rules.profiles.find((one) => one.courier_code === courier);
  return { courier, name: profile?.name ?? DEFAULT_PROFILE };
}
