// Typed wrappers around the Tauri commands of the Parse rules page: every part of `parser.toml`,
// the label profiles, and the lists written whole, the images that are not couriers among them. The
// Rust side sends snake_case fields; the types here match it.

import { invoke } from "@tauri-apps/api/core";
import type { LogoAnswer, ProfileOn } from "./batch";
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

// A logo of a label profile, or an image that is not a courier, by the hash the program knows it by,
// with the owner's description.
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
  // The images answered *Not a courier*, in file order.
  not_couriers: Logo[];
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
  | { kind: "packing_list"; entries: string[] }
  | { kind: "not_courier"; entries: Logo[] };

export type ListKind = ListEdit["kind"];

// The separators of item names, a list of the page that is kept in `config.toml` (`api/itemNames`).
export type ItemNamesEdit = { kind: "item_names"; entries: string[] };

export const parseRules = (): Promise<ParseRules> => invoke("parse_rules");

export const writeList = (edit: ListEdit): Promise<ParseRules> => invoke("parse_list_write", { edit });

export const addProfile = (edit: Profile): Promise<ParseRules> => invoke("profile_add", { edit });

// The profile `name` of the courier `courier` (its code) as its form leaves it; a logo left out is
// forgotten. A name is unique among its courier's profiles only.
export const changeProfile = (courier: string, name: string, edit: Profile): Promise<ParseRules> =>
  invoke("profile_change", { courier, name, edit });

export const deleteProfile = (courier: string, name: string): Promise<ParseRules> =>
  invoke("profile_delete", { courier, name });

// The logo `hash` moved with its note to the profile or the images that are not couriers `to` names.
export const moveLogo = (hash: string, to: LogoAnswer): Promise<ParseRules> => invoke("logo_move", { hash, to });

// Where a logo can be moved: its words on the list, and where it goes.
export interface LogoTarget {
  label: string;
  to: LogoAnswer;
}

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
export const profilesOn = (rules: ParseRules): ProfileOn[] => {
  const on = rules.profiles
    .filter((profile) => profile.enabled)
    .map((profile) => ({
      courier: profile.courier_code,
      courier_name: rules.couriers.find((courier) => courier.code === profile.courier_code)?.name ?? profile.courier_code,
      name: profile.name,
    }));
  // Each courier with no profile at all, under the name the profile an answer makes for it; one whose
  // profiles are off is found by *Try disabled*.
  const none = rules.couriers
    .filter((courier) => !rules.profiles.some((profile) => profile.courier_code === courier.code))
    .map((courier) => ({ courier: courier.code, courier_name: courier.name, name: DEFAULT_PROFILE }));
  return [...on, ...none];
};

// The profile *New courier* made with the courier `code`, as a logo answer names it.
export function newCourierProfile(rules: ParseRules, code: string): { courier: string; name: string } {
  const profile = rules.profiles.find((one) => one.courier_code === code);
  return { courier: code, name: profile?.name ?? DEFAULT_PROFILE };
}
