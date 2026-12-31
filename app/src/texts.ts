// Every screen text of the PC app, in English. Components import from here; no screen text is
// written in a component. A screen with many texts has its own module (`dayTexts.ts`,
// `searchTexts.ts`), joined here.

import { count } from "./count";
import { searchTexts } from "./searchTexts";
import { summaryTexts } from "./summaryTexts";
import { rangeTexts } from "./rangeTexts";
import { remindersTexts } from "./remindersTexts";
import { reprintTexts } from "./reprintTexts";
import { settingsTexts } from "./settingsTexts";
import { shopsPageTexts } from "./shopsPageTexts";
import { archiveTexts } from "./archiveTexts";
import { checkTexts } from "./checkTexts";
import { courierTexts } from "./courierTexts";
import { parseRulesTexts } from "./parseRulesTexts";
import { profileTexts } from "./profileTexts";
import { readTexts } from "./readTexts";
import { findingsTexts } from "./findingsTexts";
import { questionTexts } from "./questionTexts";
import { dayTexts } from "./dayTexts";
import { planTexts } from "./planTexts";
import { repeatsTexts } from "./repeatsTexts";
import { sortRulesTexts } from "./sortRulesTexts";
import { labelOrderTexts } from "./labelOrderTexts";
import type { Choice } from "./lib/confirm.svelte";

export const texts = {
  title: "Packing",
  // The *no* of the app's own yes-or-no dialog.
  confirmCancel: "Cancel",
  // Changes not saved are about to be left: `name`, what was changed, where the page alone does not say it.
  askUnsaved: (name: string | null, ready: boolean): Choice => ({
    title: name === null ? "Save the changes?" : `Save the changes to ${name}?`,
    body: ready ? null : "The changes cannot be saved yet: a box is empty or wrong.",
    ok: "Save",
    okOff: !ready,
    other: "Discard",
  }),

  // The line the Sort rules screen and the Plan screen show while the rule's only group has no
  // filter, so every order goes into one PDF. The Day screen has no line.
  noGroups: "No groups yet: all orders go into one PDF",

  nav: {
    search: "Search",
    stats: "Stats",
    reminders: "Reminders",
    shops: "Shops",
    sortRules: "Sort rules",
    parseRules: "Parse rules",
    settings: "Settings",
    // Opens the menu of the screens not used every day.
    more: "More",
    // Closes a screen opened over the current one.
    close: "Close",
    togglePanel: "Show or hide the panel (Ctrl+B)",
  },

  // The side panel: the dates by month.
  panel: {
    // The head over today's row, then the one over the months of the days before.
    dates: "Dates",
    past: "Past dates",
    damaged: "damaged",
    menu: "More",
    openFolder: "Open folder",
  },

  start: {
    ask: "Where should the data be kept?",
    explain:
      "The input PDFs and group PDFs are kept there, one folder per date.",
    // The suggested folder: `packing-data` beside the program, so the program folder can be copied whole.
    nextToProgram: "Next to the program",
    folder: (exeDir: string) => `${exeDir}\\packing-data`,
    useThisFolder: "Use this folder",
    chooseFolder: "Choose another folder",
  },

  day: dayTexts,

  newBatch: {
    title: (n: number) => `New batch ${n}`,
    // The amendment's PDF selection page is
    // the same screen, titled *Amend batch `<b>`*.
    amendTitle: (n: number) => `Amend batch ${n}`,
    cancel: "Cancel",
    dropHint: "Drop input PDFs here, or",
    addFiles: "Add files",
    pages: (n: number) => `${count(n, "page", "pages")}`,
    // A file's modify time, which is when it was downloaded: "downloaded 11:02".
    downloaded: (time: string) => `downloaded ${time}`,
    open: "Open",
    remove: "×",
    removeTitle: "Remove this file",
    // The same, grey while the labels are read.
    removeWaits: "Files cannot be removed while the labels are being read",
    selected: (files: number, pages: number) =>
      `${count(files, "file", "files")} · ${count(pages, "page", "pages")}`,
    read: "Read labels",
    // "Reading labels: page 143 of 257 (file 1 of 2)".
    reading: (page: number, pages: number, file: number, files: number) =>
      `Reading labels: page ${page} of ${pages} (file ${file} of ${files})`,
  },

  summary: summaryTexts,
  // The Stats page of the title bar: the figures of several dates.
  range: rangeTexts,
  reminders: remindersTexts,
  reprint: reprintTexts,

  shops: {
    title: (orders: number) => (orders === 1 ? "Which account is this order for?" : "Which account are these orders for?"),
    intro: "The account of each shop will be remembered.",
    // The shop's box, its name for a screen reader, and the name read under it once it is changed.
    shop: "Shop",
    shopOf: (read: string) => `Shop read as ${read}`,
    read: (name: string) => `Read as ${name}`,
    orders: (n: number) => count(n, "order", "orders"),
    choose: "Choose an account",
    newAccount: "New account",
    // A new account another row of the question names.
    made: (name: string) => `New: ${name}`,
    newName: "Name of the new account",
    accountOf: (who: string) => `Account of ${who}`,
    save: "Save",
    // The tooltip of **Save** while a row has no shop or no account.
    saveWaits: "Fill in the shop and the account on each row first",
  },

  logo: {
    title: "Which courier uses this logo?",
    // The doc's counts line: "4 pages · 4 orders".
    counts: (pages: number, orders: number) =>
      `${count(pages, "page", "pages")} · ${count(orders, "order", "orders")}`,
    // The label page the logo is on, read by a screen reader.
    page: "The label page",
    // A label profile's button: its courier alone when no other profile of that courier is on, else
    // "SPX · Hemat".
    profile: (courier: string, name: string, alone: boolean) => (alone ? courier : `${courier} · ${name}`),
    notCourier: "Not a courier",
    dontKnow: "I don't know",
    skipAll: "Skip all",
  },
  couriers: courierTexts,
  parseRules: parseRulesTexts,
  profiles: profileTexts,

  plan: planTexts,
  repeats: repeatsTexts,

  settings: settingsTexts,
  shopsPage: shopsPageTexts,
  archive: archiveTexts,
  check: checkTexts,
  readProblems: readTexts,
  findings: findingsTexts,
  questions: questionTexts,

  sortRules: sortRulesTexts,
  labelOrder: labelOrderTexts,

  // Find saved orders by a filter made with the boxes; searching changes nothing.
  search: searchTexts,
} as const;

// The stage of a running save, from the `save-progress` event — the stage in plain words with the pages done. The Plan screen
// shows this with a progress bar; before the first event it shows `plan.saving`.
export function saveStageText(
  stage: "CopyingInputs" | "Writing" | "Verifying" | "Saving",
  page: number,
  pages: number,
): string {
  switch (stage) {
    case "CopyingInputs":
      return texts.plan.saveCopying;
    case "Writing":
      return texts.plan.saveWriting(page, pages);
    case "Verifying":
      return texts.plan.saveVerifying;
    case "Saving":
      return texts.plan.saveCommitting;
  }
}

// The line above the Search screen's rows: "3 orders in 2 batches".
export function searchSummary(orders: number, batches: number): string {
  return texts.search.summary(orders, batches);
}
