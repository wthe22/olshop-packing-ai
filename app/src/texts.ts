// Every screen text of the PC app, in English. Components import from here; no screen text is
// written in a component. The Search and Settings screens' texts and archiving's are their own
// files, joined here.

import type { Choice, Question } from "./lib/confirm.svelte";
import { count } from "./count";
import { searchTexts } from "./searchTexts";
import { settingsTexts } from "./settingsTexts";
import { accountsTexts } from "./accountsTexts";
import { archiveTexts } from "./archiveTexts";
import { readTexts } from "./readTexts";

// "1", "1 and 3", "1, 2 and 3".
function listed(numbers: number[]): string {
  return numbers.length < 2
    ? numbers.join("")
    : `${numbers.slice(0, -1).join(", ")} and ${numbers[numbers.length - 1]}`;
}

export const texts = {
  title: "Packing",
  // The *no* of the app's own yes-or-no dialog.
  confirmCancel: "Cancel",

  // The line the Sort rules screen and the Plan screen show while the rule's only group has no
  // filter, so every order goes into one PDF. The Day screen has no line.
  noGroups: "No groups yet: all orders go into one PDF",

  nav: {
    search: "Search",
    accounts: "Accounts",
    sortRules: "Sort rules",
    settings: "Settings",
    // Closes a screen opened over the current one.
    close: "Close",
    togglePanel: "Show or hide the panel (Ctrl+B)",
  },

  // The side panel: the dates by month.
  panel: {
    dates: "Dates",
    today: "today",
    damaged: "damaged",
    menu: "More",
    openFolder: "Open folder",
  },

  start: {
    welcome: "Welcome to Packing",
    ask: "Where should Packing keep its data?",
    explain:
      "The labels, group PDFs and summary PDFs are kept there, one folder per date.",
    // The suggested folder: `packing-data` beside the program, so the program folder can be copied whole.
    nextToProgram: "Next to the program",
    folder: (exeDir: string) => `${exeDir}\\packing-data`,
    useThisFolder: "Use this folder",
    chooseFolder: "Choose another folder",
  },

  day: {
    // A group row's **▸**: the orders of one order content.
    runOrders: (n: number) => count(n, "order", "orders"),
    // The title is the date, "Wed, 7 Oct 2026", marked *today* when it is; its counts stand beside
    // it, "2 batches  729 orders  5 group PDFs  1 reprint"; a day with no reprint shows no count of them.
    today: "today",
    // The batch flow's title on a date that is not today, which the batch is saved into.
    notToday: "not today",
    stats: (batches: number, orders: number, pdfs: number, reprints: number) =>
      [
        { n: batches, word: batches === 1 ? "batch" : "batches" },
        { n: orders, word: orders === 1 ? "order" : "orders" },
        { n: pdfs, word: pdfs === 1 ? "group PDF" : "group PDFs" },
        { n: reprints, word: reprints === 1 ? "reprint" : "reprints" },
      ].filter((stat, i) => i < 3 || stat.n > 0),
    nothing: "Nothing saved on this date yet.",
    newBatch: "+ New batch",
    // *New batch* on a date that is not today is muted, and asks before the batch starts.
    newBatchNotToday: (day: string) => `${day} is not today: a new batch is saved into ${day}`,
    askNotToday: (day: string, today: string, past: boolean): Question => ({
      title: `Add a new batch to ${day}?`,
      body: `Today is ${today}. This adds the new batch to a ${past ? "past" : "future"} day, not to today.`,
      ok: "Add",
    }),
    // A batch card's title, "Batch 2", and what follows it, "saved 09:12 · 2 files · 129 orders".
    batch: (n: number) => `Batch ${n}`,
    batchFacts: (time: string, files: number, orders: number) =>
      `saved ${time} · ${count(files, "file", "files")} · ${count(orders, "order", "orders")}`,
    // How many accounts the batch's orders are of: "3 accounts".
    batchAccounts: (n: number) => count(n, "account", "accounts"),
    open: "Open",
    // **Print** opens the print preview over the app; a group PDF is then marked *Sent 09:14*,
    // whose ✕ takes the mark back when the print was cancelled or failed.
    print: "Print",
    printTitle: (file: string) => `Print ${file}`,
    sent: (time: string) => `Sent ${time}`,
    unsend: (file: string) => `Not sent: take back the Sent mark of ${file}`,
    // The **Printed** tick beside *Open* on each group PDF. The tick carries no word, so this is
    // its accessible name and tooltip; it names the file, so a screen reader reads one row's tick
    // apart from another's.
    printedLabel: (file: string) => `Printed ${file}`,
    openFolder: "Open folder",
    // A batch's *Summary* and *Day summary* open the Summary screen.
    summary: "Summary",
    // The words of a card's counts, each count in a column of its own after its number: a group
    // PDF's orders and their order contents ("88 orders  3 contents"), a reprint's orders and pages.
    orderWord: (n: number) => (n === 1 ? "order" : "orders"),
    contentWord: (n: number) => (n === 1 ? "content" : "contents"),
    pageWord: (n: number) => (n === 1 ? "page" : "pages"),
    // A batch's copies left out (repeats, orders saved earlier), expanding to one line each.
    leftOut: (n: number) => `Left out: ${n} ▸`,
    // "580000000000000042 · labels_3.pdf p. 12–13 · repeat in this batch: the copy in labels_1.pdf p. 4 stays".
    leftOutRepeat: (order: string, where: string, keptInput: string, keptPage: number) =>
      `${order} · ${where} · repeat in this batch: the copy in ${keptInput} p. ${keptPage} stays`,
    leftOutNone: (order: string, where: string) => `${order} · ${where} · repeat in this batch: every copy left out`,
    leftOutSaved: (order: string, where: string, batch: number) =>
      `${order} · ${where} · saved earlier in batch ${batch}`,
    // "labels_3.pdf p. 12–13".
    pages: (input: string, start: number, end: number) =>
      start === end ? `${input} p. ${start}` : `${input} p. ${start}–${end}`,
    // An output found missing or changed when the date opened; **Restore** writes it again.
    problem: (kind: "missing" | "changed") => `⚠ ${kind}`,
    restore: "Restore",
    // A file of the date changed outside the program: named with the lines that differ
    // from the journal, and three answers, each with what it does.
    edited: (files: string[]) =>
      `${files.join(", ")} ${files.length === 1 ? "was" : "were"} changed outside the program`,
    editedLine: (number: number, column: string | null) =>
      column === null ? `Line ${number}` : `Line ${number} · ${column}`,
    editedJournal: "Journal",
    editedFile: "File",
    editedMore: (n: number) => `${n} more ${n === 1 ? "change" : "changes"}`,
    rebuild: "Rebuild",
    rebuildTitle: "Write the files again from the journal now: the change is lost",
    readOnly: "Read only",
    readOnlyTitle: "Show the files as they are and save nothing to this date until the program starts again",
    ignore: "Ignore",
    ignoreTitle: "Show the files as they are; the next save to this date writes them again from the journal",
    editedReadOnly: "Read only until the program starts again: nothing of this date is saved.",
    restoreFailed: (file: string, errors: string[]) =>
      `${file} was not restored: the written file did not pass the check. ${errors.join(" ")}`,
    // The Reprints card: "Reprints · 2 files · 5 orders", then one row per reprint,
    // "R1   made 09:40   3 orders  3 pages", and its orders under *Orders ▸*.
    reprints: (files: number, orders: number) =>
      `Reprints · ${count(files, "file", "files")} · ${count(orders, "order", "orders")}`,
    reprintCode: (n: number) => `R${n}`,
    reprintMade: (time: string) => `made ${time}`,
    reprintOrders: "Orders",
    // An order of a reprint whose batch was reverted since: only the record's facts are left.
    savedIn: (day: string, batch: number) => `saved ${day} in batch ${batch}`,
    daySummary: "Day summary",
    writingAccountSummary: (account: string) => `Writing the summary of ${account}`,
    // The dialog while a file is written that the owner waits for: the day summary, or an output
    // that *Open* found missing.
    writingDaySummary: "Writing the day summary",
    writingAgain: (file: string) => `Writing ${file} again`,
    amended: " · amended",
    // The data folder also holds data of an older version, which is not read; dates of v0.7 are
    // read, but their files are not found until the Update at the start has moved them (shown only
    // in read-only mode, as the start asks first).
    older: (version: string, names: string[]) =>
      version === "v0.7"
        ? `These dates still keep their files in the input and output folders of Packing v0.7 (${names.join(", ")}). Start the program again and choose Update to move them.`
        : `This folder also holds data of Packing ${version} (${names.join(", ")}). It is not read.`,
    // The batch's stored warnings, expanding to the texts.
    warnings: (n: number) => `Warnings: ${n} ▸`,
    warningsNone: "Warnings: none",
    // The verifier's errors of a batch saved anyway, expanding to the texts. Shown until the batch is reverted or amended.
    savedWithErrors: (n: number) => `Saved with ${count(n, "error", "errors")} ▸`,
    // The green line after *Save batch*, shown for a few seconds.
    saved: (n: number, pdfs: number) =>
      `Batch ${n} saved: ${count(pdfs, "group PDF", "group PDFs")} and the summary PDF.`,
    // The same line after a revert that saved the batch's PDFs: the folder, in the date folder.
    revertSaved: (n: number, folder: string) => `Batch ${n} undone. Its label PDFs are in ${folder}.`,
    // The title of the folder picker after *Save*.
    revertFolder: (n: number) => `Choose where to keep the label PDFs of batch ${n}`,
    loading: "Loading",
    // *Amend* and *Revert*, on the newest batch only.
    amend: "Amend",
    revert: "Revert",
    // The questions before *Revert* and *Amend*. A revert keeps a copy of the batch's label PDFs in a
    // folder the owner picks, or none. An amend redoes the batch with its sort rule, so the
    // question names it.
    askRevert: (n: number, pdfs: number): Choice => ({
      title: `Undo batch ${n}?`,
      body: `Its ${count(pdfs, "group PDF", "group PDFs")} and summary PDF are removed. Save asks for a folder to copy its label PDFs into; Discard keeps no copy. Throw away its printed labels.`,
      ok: "Save",
      other: "Discard",
    }),
    askAmend: (n: number, rule: string): Question => ({
      title: `Redo batch ${n}?`,
      body: `Its labels are read again with the sort rule ${rule}. After saving, print its PDFs again.`,
      ok: "Redo",
    }),
    // While *Amend* reads the batch's own label files again (the
    // `read-progress` event), shown with a progress bar before the Plan screen opens.
    amendReading: (page: number, pages: number) =>
      `Reading the batch's labels: page ${page} of ${pages}`,
    // Changing the day while a draft is open asks first; the batch being
    // prepared is thrown away. (The Plan screen's top *Back* never asks.)
    askDiscardDraft: {
      title: "Discard the batch being prepared?",
      body: "It is not saved yet and will be lost.",
      ok: "Discard",
    },
  },

  newBatch: {
    title: (n: number) => `New batch ${n}`,
    // The amendment's PDF selection page is
    // the same screen, titled *Redo batch `<b>`*.
    amendTitle: (n: number) => `Redo batch ${n}`,
    cancel: "Cancel",
    dropHint: "Drop label PDFs here, or",
    addFiles: "Add files",
    pages: (n: number) => `${count(n, "page", "pages")}`,
    // A file's modify time, which is when it was downloaded: "downloaded 11:02".
    downloaded: (time: string) => `downloaded ${time}`,
    usedInBatch: (n: number) => `used in batch ${n}`,
    // A file whose bytes equal a listed file: it is not listed again.
    sameFile: (name: string, listed: string) => `${name} is the same file as ${listed}: listed once.`,
    remove: "×",
    removeTitle: "Remove this file",
    selected: (files: number, pages: number) =>
      `Selected: ${count(files, "file", "files")} · ${count(pages, "page", "pages")}`,
    read: "Read labels",
    // "Reading labels: page 143 of 257 (file 1 of 2)".
    reading: (page: number, pages: number, file: number, files: number) =>
      `Reading labels: page ${page} of ${pages} (file ${file} of ${files})`,
  },

  // One unseen logo of the batch, asked about before the
  // Plan screen. The buttons are the courier names, then *Not a courier*, *I don't know* and
  // *Skip all*; Esc skips only the one logo shown.
  // The shop prompt: an account for each sender no account lists, and for the labels with no sender.
  // The Summary screen: a batch's or the date's summary as its PDF shows it, read in the app.
  summary: {
    batch: (n: number) => `Summary · Batch ${n}`,
    day: "Day summary",
    allAccounts: "All accounts",
    account: "Account",
    pdf: "PDF",
    pdfTitle: "Write this summary as a PDF and open it",
    back: "Back",
    loading: "Reading the summary",
  },
  shops: {
    title: "Which account are these orders for?",
    intro: "A shop is remembered with its account.",
    orders: (n: number) => count(n, "order", "orders"),
    choose: "Choose an account",
    newAccount: "New account",
    // A new account another row of the question names.
    made: (name: string) => `New: ${name}`,
    newName: "Name of the new account",
    accountOf: (who: string) => `Account of ${who}`,
    back: "Back",
    continue: "Continue",
  },

  logo: {
    title: "Which courier is this logo?",
    tagTitle: (tag: string) => `Which courier serves instant labels tagged ${tag}?`,
    // The doc's counts line: "4 pages · 4 orders".
    counts: (pages: number, orders: number) =>
      `${count(pages, "page", "pages")} · ${count(orders, "order", "orders")}`,
    notCourier: "Not a courier",
    dontKnow: "I don't know",
    skipAll: "Skip all",
  },

  plan: {
    // The batch names the set it is packed with:
    // "Batch 3 · set default · 2 files · 257 pages · 256 orders · 0 already saved".
    // The header around the **Sort rule** list: "Batch 3", then "2 files · 257 pages · …".
    batch: (batch: number) => `Batch ${batch}`,
    sortRule: "Sort rule",
    counts: (files: number, pages: number, orders: number, alreadySaved: number) =>
      `${count(files, "file", "files")} · ${count(pages, "page", "pages")} · ${count(orders, "order", "orders")} · ${alreadySaved} already saved`,
    // Under **Warnings ▸**, the warnings about no one file.
    otherWarnings: "Other",
    // After the header when the batch held repeats: "14 copies left out ▸".
    leftOut: (n: number) => `${count(n, "copy", "copies")} left out ▸`,
    changeRepeats: "Change",
    warnings: (n: number) => `Warnings: ${n} ▸`,
    warningsNone: "Warnings: none",
    use: "Use",
    group: "Group",
    orders: "Orders",
    runs: "Contents",
    fileName: "File name",
    rest: "(the rest)",
    // A group that takes 0 orders.
    noPdf: "0 orders — no PDF",
    skipped: "skipped for this batch",
    moveUp: "Move up",
    moveDown: "Move down",
    expand: "Order contents",
    collapse: "Hide order contents",
    addGroup: "Add Group",
    editRule: "Edit sort rule",
    addCode: "Code",
    addName: "Name",
    addCondition: "Condition",
    addSubmit: "Add",
    addCancel: "Cancel",
    // A new batch and an amend alike.
    save: "Save batch",
    // While *Save batch* runs — the stage and a progress bar. `saving` shows before the first `save-progress`.
    saving: "Saving",
    saveCopying: "Copying inputs",
    saveWriting: (done: number, all: number) => `Writing file ${done + 1} of ${all}`,
    saveVerifying: "Verifying the outputs",
    saveCommitting: "Saving",
    // The check before saving found something — the two lists, kept apart, with
    // *Save anyway* and *Cancel — nothing is saved*.
    checkTitle: "The verifier found the outputs differ from the record.",
    checkErrors: (n: number) => `Errors: ${n}`,
    checkWarnings: (n: number) => `Warnings: ${n}`,
    saveAnyway: "Save anyway",
    saveCancel: "Cancel — nothing is saved",
    amendTitle: (n: number) => `Redo batch ${n}`,
    // The second of two PDFs with the same name.
    duplicate: (code: string) => `Same name as group ${code}`,
    // The top button, on a new batch and on an amend alike (the same string, so
    // one home for it). It is not a discard: it returns to the PDF selection page the batch came
    // from — the new batch's file list, or the amend's selection page — with the files still
    // listed. Only *Cancel* on that page and an amend's *Cancel amend* discard.
    back: "Back",
    // Bottom, beside *Save batch* on an amend only. It leaves the
    // batch as it was and returns to the Day screen, and never asks (it writes nothing).
    cancelAmend: "Cancel amend",
  },

  // The orders that appear more than once in the batch, and the copy of each that stays.
  repeats: {
    title: "Repeated orders in this batch",
    back: "Back",
    // "14 orders appear more than once · 14 extra copies · 14 extra pages · 3 of 5 files".
    summary: (orders: number, extra: number, pages: number, files: number, all: number) =>
      `${count(orders, "order appears", "orders appear")} more than once · ${count(extra, "extra copy", "extra copies")} · ${count(pages, "extra page", "extra pages")} · ${files} of ${all} files`,
    // "Group 1 · files 1 and 3 · 10 orders", "Group 2 · file 2 only · 4 orders".
    group: (n: number, files: number[], orders: number) =>
      `Group ${n} · ${files.length === 1 ? `file ${files[0]} only` : `files ${listed(files)}`} · ${count(orders, "order", "orders")}`,
    file: "File",
    pages: "Pages",
    copies: "Copies",
    kept: "Kept",
    leftOut: "Left out",
    keepFirst: "Keep the first copies",
    keepLast: "Keep the last copies",
    takeOut: (file: number) => `Take file ${file} out`,
    // Every copy of the group's orders left out, while the owner checks them first.
    leaveOutAll: "Leave out every copy",
    // An order's own radio that keeps none of its copies.
    none: "none",
    onlyHere: (file: number, orders: number) =>
      `File ${file} also holds ${count(orders, "order that is", "orders that are")} in no other file.`,
    byHand: "Chosen by hand",
    orders: (n: number) => count(n, "order", "orders"),
    difference: (what: "tracking_id" | "line_count" | "page_count" | "pages" | null) =>
      what === null
        ? "same"
        : `differs: ${{ tracking_id: "the tracking ID", line_count: "the item lines", page_count: "the page count", pages: "the pages" }[what]}`,
    copy: (file: number, page: number) => `file ${file} p. ${page}`,
    // "14 copies are left out; 986 of 1000 pages go on to the plan."
    foot: (left: number, pages: number, all: number) =>
      `${count(left, "copy is", "copies are")} left out; ${pages} of ${all} pages go on to the plan.`,
    continue: "Continue to the plan",
    // A copy left out, on the Plan screen's list.
    leftOutLine: (order: string, file: number, page: number, keptFile: number, keptPage: number) =>
      `${order} · file ${file} p. ${page} · the copy in file ${keptFile} p. ${keptPage} stays`,
    leftOutNone: (order: string, file: number, page: number) => `${order} · file ${file} p. ${page} · every copy left out`,
    // The file list's chip and line beside a file that holds a repeat.
    chip: (group: number) => `G${group}`,
    alsoIn: (orders: number, others: number[]) =>
      others.length === 0
        ? `${count(orders, "order", "orders")} twice in this file`
        : `${count(orders, "order", "orders")} also in file ${listed(others)}`,
    review: "Review the repeats",
  },

  settings: settingsTexts,
  accounts: accountsTexts,
  archive: archiveTexts,
  readProblems: readTexts,

  // The Sort rules screen: the rule row, the label groups with their boxes, and the file editor.
  sortRules: {
    title: "Sort rules",
    hint: "Order matters: an order goes to the first group whose filter matches.",
    rule: "Rule",
    // Drawn after a plus icon.
    newRule: "New rule",
    rename: "Rename",
    deleteRule: "Delete",
    // A rule's tab: the one the newest batch was sorted by, and one that is switched off.
    lastUsed: "last used",
    off: "off",
    // The switch on the shown rule's card, and the line beside it.
    offer: "Offer on New batch",
    on: "On",
    offWord: "Off",
    offered: "New batch offers this rule.",
    notOffered: "Kept, but New batch does not offer it.",
    // Why the switch or **Delete** cannot be used.
    keptOnlyOn: "The only rule that is on: a new batch needs one.",
    keptLast: "The last rule cannot be deleted.",
    askDiscard: (rule: string): Question => ({
      title: `Discard the changes to ${rule}?`,
      body: "They are not saved yet and will be lost.",
      ok: "Discard",
    }),
    // The groups card's head: the groups, and the count column while a batch is open.
    groups: "Group",
    inBatchHead: (n: number) => `In batch ${n}`,
    ruleName: "Rule name",
    // **+ New rule** starts with one group `Z Lainnya`, or copies the rule shown.
    copyOf: (rule: string) => `a copy of ${rule}`,
    create: "Create",
    renameTo: "Rename",
    // Why a rule name is refused, by `ruleNameProblem`.
    ruleNameProblems: {
      empty: "A rule needs a name.",
      exists: "A rule with that name is already there.",
      custom: "A name that starts with Custom - is kept for a plan changed for one batch.",
    },
    askDeleteRule: (rule: string): Question => ({
      title: `Delete the sort rule ${rule}?`,
      body: "Saved batches keep the rule they were saved with.",
      ok: "Delete",
    }),
    code: "Code",
    name: "Name",
    // A filter shown as boxes or as text: the Plan screen's one-off group switches with a button,
    // a group of the rule with two side by side.
    boxes: "Boxes",
    textView: "Text view",
    textMode: "Text",
    takesRest: "No filter: takes the rest",
    // Drawn after a plus icon.
    addGroup: "Add group",
    editFile: "Edit file as text",
    unsaved: "Unsaved changes",
    fileText: "File text",
    cancel: "Cancel",
    save: "Save",
    delete: "Delete",
    askDelete: (code: string): Question => ({ title: `Delete group ${code}?`, body: null, ok: "Delete" }),
    moveUp: "Move up",
    moveDown: "Move down",
    // The boxes: **All of these** / **Any of these**, rows and boxes inside boxes.
    allOf: "All of these",
    anyOf: "Any of these",
    addCondition: "+ condition",
    addBox: "+ group",
    removeBox: "× group",
    not: "not",
    boxEmpty: "This group is empty",
    helpExamples: "Help: examples ▸",
    // The filter language examples shown by *Help: examples ▸*.
    examples: [
      "name contains \"sepatu\"",
      "total_quantity = 1",
      "tracking_id starts_with \"JY\"",
      "courier equals \"jnt-express\"",
      "courier is_empty",
      "ship_by < \"2026-10-07\"",
      "not name contains \"sepatu\" and (name contains \"spion\" or name contains \"knalpot\")",
    ],
  },

  // Find saved orders by a filter made with the boxes; only **Reprint** writes a file.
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
