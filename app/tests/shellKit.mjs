// The faked back end and the fixtures the shell's own tests share: the commands every screen
// needs, a day's overview and a read result. No window opens and nothing is written.
//
// Run in `app/`: `npm test`.

import { answerQuestions } from "./answers.mjs";

export const { Shell } = await import("../src/lib/shell.svelte.ts");

// The day's overview the faked `day_overview` answers with.
export const overview = (batches = 2) => ({
  day: "2026-10-07",
  totals: { batches, orders: 7, files: 3, pdfs: 4, packing_lists: 4, warnings: 0 },
  batches: [],
  days: [],
  files: { files: [], read_only: false },
});

// A read result, clean unless the caller says otherwise.
export function read(overrides = {}) {
  return {
    files: 2,
    inputs: [
      { path: "C:/labels/1.pdf", name: "1.pdf", pages: 12, orders: 12, shops: ["Toko Contoh"] },
      { path: "C:/labels/2.pdf", name: "2.pdf", pages: 12, orders: 11, shops: ["Toko Contoh"] },
    ],
    shop_orders: [{ shop: "Toko Contoh", orders: 23 }],
    pages: 24,
    orders: 23,
    total_orders: 23,
    already_saved: 0,
    warnings: [],
    amend: null,
    couriers: ["J&T Express"],
    logos: [],
    repeats: [],
    saved_today: [],
    earlier: null,
    plan: { rows: [], has_duplicate_names: false, add_at: 0, no_groups: false, sort_rule: "default", reminders: [] },
    ...overrides,
  };
}

// The commands every shell test needs; a test adds its own or asks this one to fail. The app's
// own yes-or-no dialog answers yes, unless the test answers it itself after this call.
export function backend(extra = {}) {
  answerQuestions(() => true);
  return {
    panel_dates: () => ({ dates: [{ date: "2026-10-07" }] }),
    day_overview: () => overview(),
    about: () => ({ version: "0.2", pdfium: "140.0", schemas: [{ file: "day.toml", schema: "3.0" }] }),
    delete_output_pdfs_after_days: () => null,
    item_name_separators: () => '" | "',
    "plugin:event|listen": () => 1,
    "plugin:event|unlisten": () => undefined,
    ...extra,
  };
}
