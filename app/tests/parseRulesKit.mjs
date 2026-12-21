// The Parse rules page's tests' fixtures: made-up rules, a fake back end that keeps each write,
// and the lookups of the page's tables, lists and forms. Used by ParseRulesScreen.test.mjs and
// ParseRulesLists.test.mjs.

import assert from "node:assert/strict";
import { fireEvent, screen } from "@testing-library/svelte";

import { useBackend } from "./backend.mjs";

const { texts } = await import("../src/texts.ts");

const t = texts.parseRules;
// jsdom measures nothing: the bar of tabs, kept at the top, is 0 pixels tall here.
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

export const rule = (origin, caption, pattern, description = "") => ({ origin, caption, pattern, description });

export const profile = (name, courier_code, more = {}) => ({
  name,
  courier_code,
  enabled: true,
  logos: [],
  tracking_ids: [],
  keywords: [],
  ...more,
});

export function rules() {
  return {
    couriers: [
      { code: "jnt", name: "J&T Express", picked_by: null },
      { code: "gojek", name: "Gojek", picked_by: "harian" },
      { code: "kilat", name: "Kurir Kilat", picked_by: null },
    ],
    profiles: [
      profile("Default", "jnt", {
        tracking_ids: [rule(0, "", "J[XY]\\d{10}")],
        keywords: ["jet.co.id"],
        logos: [{ hash: "0123456789abcdef", description: "" }],
      }),
      profile("Default", "gojek", {
        tracking_ids: [rule(0, "Kode Pengambilan", "[A-Z]{2}\\d{4}", "pickup code")],
        keywords: ["GKS"],
      }),
      profile("Old", "gojek", { enabled: false }),
    ],
    not_couriers: [
      { hash: "1111111111111111", description: "a shop's strip" },
      { hash: "2222222222222222", description: "" },
    ],
    order_ids: [rule(0, "", "5\\d{17}"), rule(1, "No. Pesanan", "\\d{6}[0-9A-Z]{8}")],
    ship_by: [
      { origin: 0, caption: "In transit by", format: "%d/%m/%Y", description: "" },
      { origin: 1, caption: "Batas Kirim", format: "%d-%m-%Y", description: "" },
    ],
    packing_list: ["Packing List"],
  };
}

// A fake back end that keeps the rules each write makes, from `start`. A profile is found by its courier
// and name.
export function backend(start = rules()) {
  let now = start;
  let separators = [" | "];
  const same = (p, courier, name) => p.courier_code === courier && p.name === name;
  const calls = useBackend({
    parse_rules: () => now,
    item_name_separators: () => separators,
    set_item_name_separators: ({ separators: list }) => {
      if (list.some((text) => text.trim() === "")) throw "Not saved: a separator cannot be empty or only spaces.";
      return (separators = list);
    },
    courier_rename: ({ code, name }) =>
      (now = { ...now, couriers: now.couriers.map((c) => (c.code === code ? { ...c, name } : c)) }),
    courier_add: ({ edit }) =>
      (now = {
        ...now,
        couriers: [...now.couriers, { code: edit.code, name: edit.name, picked_by: null }],
        profiles: edit.tracking_id === null ? now.profiles : [...now.profiles, profile("Default", edit.code)],
      }),
    courier_delete: ({ code }) =>
      (now = {
        ...now,
        couriers: now.couriers.filter((c) => c.code !== code),
        profiles: now.profiles.filter((p) => p.courier_code !== code),
      }),
    profile_change: ({ courier, name, edit }) => {
      const taken = now.profiles.some((p) => same(p, edit.courier_code, edit.name) && !same(p, courier, name));
      if (taken) throw `There is already a profile "${edit.name}".`;
      return (now = { ...now, profiles: now.profiles.map((p) => (same(p, courier, name) ? edit : p)) });
    },
    profile_add: ({ edit }) => (now = { ...now, profiles: [...now.profiles, edit] }),
    logo_move: ({ hash, to }) => {
      const out = (logos) => logos.filter((logo) => logo.hash !== hash);
      const moved = [...now.not_couriers, ...now.profiles.flatMap((p) => p.logos)].find((logo) => logo.hash === hash);
      const profiles = now.profiles.map((p) => ({
        ...p,
        logos: to.kind === "profile" && same(p, to.courier, to.name) ? [...out(p.logos), moved] : out(p.logos),
      }));
      const not_couriers = to.kind === "not_courier" ? [...out(now.not_couriers), moved] : out(now.not_couriers);
      return (now = { ...now, profiles, not_couriers });
    },
    profile_delete: ({ courier, name }) =>
      (now = { ...now, profiles: now.profiles.filter((p) => !same(p, courier, name)) }),
    parse_list_write: ({ edit }) => {
      if (edit.kind === "not_courier") return (now = { ...now, not_couriers: edit.entries });
      if (edit.entries.length === 0) throw "Keep at least one.";
      if (edit.kind === "ship_by") now = { ...now, ship_by: edit.entries };
      if (edit.kind === "order_id") now = { ...now, order_ids: edit.entries };
      return now;
    },
  });
  return calls;
}

export const sent = (calls, command) => calls.filter((call) => call.command === command).map((call) => call.args);
export const tab = (name) => fireEvent.click(screen.getByRole("tab", { name }));
export const form = () => document.querySelector("form.form-card");
export const table = () => document.querySelector("table");
export const mode = (name) => fireEvent.click(screen.getByRole("radio", { name }));
// The list beside a form: of the couriers, or of the label profiles.
export const list = (name = t.profiles) => screen.queryByRole("navigation", { name });
// A line of that list, by its name; the nth when several have it.
export const line = (name, nth = 0, of = list()) =>
  [...of.querySelectorAll("button.item")].filter((one) => one.querySelector(".label").textContent === name)[nth];
// The **+** of a courier's head in the list beside the profile form.
export const addIn = (courier) =>
  [...list().querySelectorAll(".head")].find((head) => head.textContent.trim() === courier).querySelector("button");
export const heading = (name) => screen.getByRole("heading", { name });

// The couriers' table: a courier's row by its name.
export const courierRow = (name) =>
  [...document.querySelectorAll("td.name")].find((cell) => cell.textContent.trim() === name).closest("tr");

// The profiles' table: a courier's row and the rows of its profiles.
export function group(courier) {
  const head = [...document.querySelectorAll("tr.courier th")].find((th) => th.childNodes[0]?.textContent === courier);
  assert.ok(head, `a courier ${courier}`);
  return head.closest("tbody");
}

// A profile's name in its row, without its *Disabled*.
export const nameIn = (row) => row.querySelector("td.name").textContent.replace(t.disabled, "").trim();

// A profile's row in its courier's group.
export const profileRow = (courier, name) => [...group(courier).querySelectorAll("tr.profile")].find((row) => nameIn(row) === name);

// The names of a courier's profiles, in the table's order.
export const namesOf = (courier) => [...group(courier).querySelectorAll("tr.profile")].map(nameIn);
