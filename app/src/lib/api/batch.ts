// Typed wrappers around the Tauri commands for the New batch selection page and the Plan screen.
// The Rust side sends snake_case fields; the
// interfaces here match it.

import { invoke } from "@tauri-apps/api/core";
import type { InputFile } from "../inputView";
import type { PageAt, QuestionsView, ReportView } from "./read";
import type { ContentRun } from "./summary";

// One chosen label file as *New batch* shows it.
export interface FileCheck {
  path: string;
  name: string;
  // The bytes' SHA-256: a file chosen again from another folder is the same file.
  sha256: string;
  size: number;
  // `HH:MM` of the file's modified time (its download time).
  time: string;
  // `null`: the file does not open as a PDF.
  pages: number | null;
  // Why it does not open; `null` when it does.
  problem: FileProblem | null;
  used_in_batch: number | null;
}

// Why a chosen file does not open: its first bytes are not a PDF's, it asks for a password, or it
// starts as a PDF but is damaged or still downloading.
export type FileProblem = "not_pdf" | "locked" | "damaged";

// The fields every Plan row carries.
export interface PlanRowFields {
  code: string;
  name: string;
  orders: number;
  // Its order contents in printing order.
  runs: ContentRun[];
  pages: number;
  file_name: string;
  skipped: boolean;
  // The code of the earlier row whose file has the same name.
  duplicate_of: string | null;
}

// One row of the Sort screen: a plan entry the window ticks through `index`, the plan's own rest
// entry (an entry too), or the generated `? Uncategorised` row (no index, no tick).
export type PlanRow =
  | (PlanRowFields & { kind: "entry"; index: number })
  | (PlanRowFields & { kind: "rest"; index: number })
  | (PlanRowFields & { kind: "generated" });

// The Plan screen's data.
export interface PlanView {
  rows: PlanRow[];
  has_duplicate_names: boolean;
  // The sort rule is one group that takes every order: one group PDF.
  no_groups: boolean;
  // The name the plan is saved under: the chosen sort rule's, `Custom - Batch 3` once changed for
  // this batch, or an amended batch's own.
  sort_rule: string;
  // The rule of `config.toml` the plan was built from, which *Edit* opens; `null` for an
  // amend whose rule is not there any more.
  from_rule: string | null;
  // The sort rules that are on, to choose from.
  rules: string[];
  // The reminders of the batch's orders, in printing order.
  reminders: PlanReminder[];
}

// A reminder whose order is in the batch, and the group its label goes to.
export interface PlanReminder {
  order_id: string;
  // `<batch>-<code>`.
  group: string;
  notes: string;
}

// A read that stopped: the chosen files it cannot read, or a rules file that does not load.
export interface ReadStop {
  problems: ReadProblem[];
  rules: RulesFault | null;
}

// A rules file that does not load: the file, its full path, the line (0: none), that line as
// written, and why.
export interface RulesFault {
  file: string;
  path: string;
  line: number;
  text: string;
  reason: string;
}

// One problem of a stopped read: the chosen file it is about, by its path as the file list holds
// it (`null` when about no one file; two files may share a name, never a path), and what is wrong;
// the screen words each kind.
export type ReadProblem = { path: string | null } & (
  | { kind: FileProblem }
  // The same bytes as the file listed at `other`.
  | { kind: "same_file"; other: string }
  // The same bytes as an input of a saved batch of the date.
  | { kind: "used_in"; batch: number }
  | { kind: "other"; message: string }
);

// One unseen logo as the logo prompt shows it: the
// image's hash, how many pages and orders carry it, and the logo as printed — a PNG data URL,
// `null` when no page could be read (the screen shows the hash then).
export interface LogoView {
  hash: string;
  pages: number;
  orders: number;
  picture: string | null;
  // The label page carrying it, drawn whole; null when it could not be read.
  page: string | null;
  // The token of that page most like its tracking ID, for a new courier's form; null: none.
  tracking_id: string | null;
  // The input PDFs whose pages carry it, by their place in the reading order (from 0).
  files: number[];
}

// One input PDF as read: the path it was chosen from (a repeat's file number counts in the list of
// them), its name and pages, the orders it holds a label of (saved earlier or a repeat's copy left
// out included) and their shops.
export interface InputView {
  path: string;
  name: string;
  pages: number;
  orders: number;
  shops: string[];
}

// A label profile that is on, as the logo prompt offers it: its courier's code and name, and its own
// name, unique among that courier's profiles only.
export interface ProfileOn {
  courier: string;
  courier_name: string;
  name: string;
}

// What reading ends with.
export interface ReadResult {
  files: number;
  // The input PDFs read, in reading order, and the batch's shops by name, `null` last when a label
  // names none: what the Plan screen shows to check the files chosen.
  inputs: InputView[];
  batch_shops: (string | null)[];
  pages: number;
  orders: number;
  total_orders: number;
  already_saved: number;
  // What the read could not do, counted and per file.
  report: ReportView;
  // The Order IDs, tracking IDs and couriers to ask about, after the logos.
  questions: QuestionsView;
  // The batch being redone when this read is an amend; `null` for a new batch.
  amend: number | null;
  // The courier names the courier questions offer, in `parser.toml` order.
  couriers: string[];
  // The couriers' IDs, which a *New courier* cannot be given.
  courier_codes: string[];
  // The label profiles that are on, in file order: the logo prompt's buttons.
  profiles: ProfileOn[];
  // Whether a label profile is off: the questions offer *Try disabled*.
  any_disabled: boolean;
  // The header-band images the courier data does not know; empty when every logo is
  // known and no prompt is needed.
  logos: LogoView[];
  // The account question, asked after the logos; no rows when every order has an account.
  shops: ShopPromptView;
  // The orders that appear more than once, or that a batch of the date saved with another label,
  // in reading order.
  repeats: RepeatView[];
  // The orders a batch of the date saved that the files print the same: left out.
  saved_today: { order_id: string; batch: number }[];
  // What *Check* found on the 7 dates before; `null` until it is pressed.
  earlier: EarlierView[] | null;
  plan: PlanView;
}

// What two copies of an order differ in, the first that can be named.
export type Difference = "tracking_id" | "courier" | "line_count" | "page_count" | "pages";

// An order of the batch, or of the date checked, that a batch of an earlier date saved; `difference`
// `null`: the same label. `file` and its pages hold the copy the batch, or the date, has now.
export interface EarlierView {
  order_id: string;
  day: string;
  batch: number;
  difference: Difference | null;
  file: InputFile;
  page_start: number;
  page_end: number;
}

// The account question: each shop name no account has.
export interface ShopPromptView {
  // The accounts the lists offer, in the order they were made.
  accounts: string[];
  shops: ShopRowView[];
}

// A shop name no account has: the name as first read, its orders, the input PDFs holding them by
// their place in the reading order (from 0), and the first page of its first order.
export interface ShopRowView {
  name: string;
  orders: number;
  files: number[];
  at: PageAt;
}

// Where the owner puts a shop: an account already listed, or a new one by this name.
export type ShopAccount = { listed: string } | { new: string };

// *Continue*: every row's answer: the name read, the shop as the owner leaves it (the name read, or
// text its labels print in place of a name read wrong), and its account.
export interface ShopAnswer {
  shops: { read: string; shop: string; account: ShopAccount }[];
}

// A repeated order, as the file list shows it after a read. Copies that print the same keep the
// first without asking; an order whose copies differ waits for the owner's pick.
export interface RepeatView {
  order_id: string;
  // `null`: every page of every copy prints the same, and the first is kept without asking.
  difference: Difference | null;
  copies: RepeatCopy[];
  // The copy that stays, by its `copy`; `null` when every copy is left out.
  kept: number | null;
  // The owner picked the copy kept, or none.
  picked: boolean;
  // A batch of the date saved the order with another label: a copy picked is saved again in this
  // batch, none keeps that batch's. `null` for an order only repeated in the files.
  saved: SavedLabel | null;
}

// The batch of the date that saved the order, its label as saved there.
export interface SavedLabel {
  batch: number;
  courier: string | null;
  tracking_id: string | null;
}

export interface RepeatCopy {
  // Its place in the batch's copies: what a pick names.
  copy: number;
  // The file's number in the batch, from 1.
  file: number;
  page_start: number;
  page_end: number;
  courier: string | null;
  tracking_id: string | null;
}

// What *Amend* opens with: the batch being redone, its `download/`
// files (the selection page's starting list, in the `state.json` order) and the read of those
// files as an amendment — the Plan screen shows `read` at once, the draft open.
export interface AmendStart {
  batch: number;
  files: FileCheck[];
  // The read of the batch's own files, shaped as `readLabels` returns for an amend.
  read: ReadResult;
}

// The owner's answer about one unseen logo, as Rust's `LogoAnswer`
// reads it (`kind` is the tag). *Skip all* is the screen's alone: it sends nothing.
export type LogoAnswer =
  | { kind: "profile"; courier: string; name: string }
  | { kind: "not_courier" }
  | { kind: "skip" };

// What *Save batch* wrote, and the check before saving's findings when it
// stopped or the owner chose *Save anyway*.
export interface SaveResult {
  batch: number;
  pdfs: number;
  // Whether the batch was written; `false` when the check found something and *Save anyway* was
  // not chosen. The Plan screen then keeps the draft and shows the findings dialog.
  saved: boolean;
  // The check's errors (the dialog's first list, kept apart from the warnings).
  errors: string[];
  // The check's warnings (the dialog's second list).
  warnings: string[];
  // What failed after the commit: the batch is saved, and the next start asks to finish it.
  after_save: string[];
}

// The `read-progress` event payload.
export interface ReadProgress {
  page: number;
  pages: number;
}

// The `save-progress` event payload: the stage, with the steps done of all steps.
export interface SaveProgress {
  stage: "CopyingInputs" | "Writing" | "Verifying" | "Saving";
  page: number;
  pages: number;
}

// A plan change from the window: a group unticked for this batch only, or ticked again. Every other
// change is made to the sort rule.
export type PlanEdit = { kind: "set_skipped"; index: number; skipped: boolean };

// `redo` is the batch an amend's selection page redoes: a file is never *used in* it.
// `day` is the date on screen, which the batch is for.
export const checkFiles = (day: string, paths: string[], redo: number | null): Promise<FileCheck[]> =>
  invoke("check_files", { day, paths, redo });

// *Read labels*: read the chosen files. A new batch reads with the preselected sort rule (the Sort
// screen chooses another); `redo` is the batch being redone when the read comes from the amend's
// selection page, which reads with that batch's rule. A stop rejects with a `ReadStop`, and the read
// that stood stays.
// The selection is read exactly as it stands: the batch's own inputs in their recorded order, an
// added file where the owner put it, a file taken off the list not read at all. `first`: the listed
// files read before the rest (those with problems); once they are read, a `read-early` event carries
// the read with them new and the rest as they stood.
// `day` is the date on screen, which the batch is read for and saved into.
export const readLabels = (day: string, paths: string[], first: string[], redo: number | null): Promise<ReadResult> =>
  invoke("read_labels", { day, paths, first, redo });

// What a rejected read carries: the back end's `ReadStop`, or any other failure as a stop about no
// one file.
export function readStopOf(error: unknown): ReadStop {
  if (typeof error === "object" && error !== null && "problems" in error) {
    return error as ReadStop;
  }
  return { problems: [{ path: null, kind: "other", message: String(error) }], rules: null };
}

// The Plan screen's **Sort rule**: the plan built again from another rule.
export const chooseRule = (name: string): Promise<PlanView> => invoke("choose_rule", { name });

export const cancelRead = (): Promise<void> => invoke("cancel_read");

// Answer the logo prompt about one unseen logo: the back end
// applies it to the open draft and returns the refreshed read result.
export const answerLogo = (hash: string, answer: LogoAnswer): Promise<ReadResult> =>
  invoke("answer_logo", { hash, answer });

// *Continue* on the shop prompt: the shops are written into the accounts and the draft's orders
// get their accounts; the refreshed read result.
export const answerShop = (answer: ShopAnswer): Promise<ReadResult> =>
  invoke("answer_shop", { answer });

export const checkCondition = (condition: string): Promise<void> =>
  invoke("check_condition", { condition });

export const plan = (edits: PlanEdit[]): Promise<PlanView> =>
  invoke("plan", { edits });

// A repeated order's copy picked, or `null` to leave every copy out: the read as it now is.
export const pickCopy = (orderId: string, copy: number | null): Promise<ReadResult> =>
  invoke("pick_copy", { pick: { order_id: orderId, copy } });

// *Check*: the read, with the batch's orders saved on the 7 dates before.
export const checkEarlier = (): Promise<ReadResult> => invoke("check_earlier");

// *Save batch*: `saveAnyway` is the findings dialog's *Save anyway*, `false`
// (the default) for a normal save.
export const saveBatch = (saveAnyway = false): Promise<SaveResult> =>
  invoke("save_batch", { saveAnyway });

export const discardDraft = (): Promise<void> => invoke("discard_draft");

// × on a file of the read: the file taken out of the batch, with what was given on its pages and the
// copies picked in it, and the batch worked out again from the pages already read: the read as it
// now is. No file is read again.
export const takeOffFile = (path: string): Promise<ReadResult> => invoke("take_off_file", { path });

// New batch's **Open**: the bytes of a listed input PDF, for the app's viewer; one gone from disk since
// it was listed is an error that names it.
export const inputPdf = (path: string): Promise<ArrayBuffer> => invoke("input_pdf", { path });

// The viewer's **Open with default app** on an input PDF: the file in the PC's PDF viewer.
export const openInput = (path: string): Promise<void> => invoke("open_input", { path });

// *Amend* `batch`, the newest (one that no longer is, because another copy of the app saved since,
// is refused): read the batch's own inputs (`input\`) again and return
// its file list with the read, so the Plan screen opens at once with the draft open. Nothing is
// written until **Save batch `<b>` again** (`saveBatch`); the list is what the Plan screen's
// *Back* shows on the selection page.
export const startAmend = (day: string, batch: number): Promise<AmendStart> =>
  invoke("start_amend", { day, batch });
