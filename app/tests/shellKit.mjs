// The faked back end and the fixtures the shell's own tests share: the commands every screen
// needs, a day's overview and a read result. No window opens and nothing is written.
//
// Run in `app/`: `npm test`.

import { answerQuestions } from "./answers.mjs";
import { dayOverview, input, readOf } from "./fixtures.ts";

export const { Shell } = await import("../src/lib/shell.svelte.ts");

// The day's overview the faked `day_overview` answers with.
export const overview = (batches = 2) => dayOverview([], { totals: { batches, orders: 7 } });

// A read result, clean unless the caller says otherwise.
export const read = (more = {}) =>
  readOf([input("1.pdf", 12, { shops: ["Toko Contoh"] }), input("2.pdf", 11, { shops: ["Toko Contoh"] })], more);

// The commands every shell test needs; a test adds its own or asks this one to fail. The app's
// own yes-or-no dialog answers yes, unless the test answers it itself after this call.
export function backend(extra = {}) {
  answerQuestions(() => true);
  return {
    panel_dates: () => ({ dates: [{ date: "2026-10-07" }] }),
    day_overview: () => overview(),
    unfinished_changes: () => [],
    about: () => ({ version: "0.2", pdfium: "140.0", schemas: [{ file: "day.toml", schema: "3.0" }] }),
    delete_output_pdfs_after_days: () => null,
    "plugin:event|listen": () => 1,
    "plugin:event|unlisten": () => undefined,
    ...extra,
  };
}
