// The made-up data the front end's tests share, each piece as the back end sends it, so a field that is gone
// or new fails the type check here and nowhere else. A test names what it is about; the rest is the plain
// case: a file of 4 pages, a label of J&T Express, a read with nothing wrong.

import type {
  FileCheck,
  InputView,
  LogoView,
  PlanRow,
  PlanView,
  ReadResult,
  RepeatCopy,
  RepeatView,
} from "../src/lib/api/batch";
import type { BatchView, DayOverview, GroupPdfView } from "../src/lib/api/day";
import type { Profile } from "../src/lib/api/parseRules";
import type {
  CourierQuestion,
  FileReport,
  OrderIdQuestion,
  PageAt,
  QuestionsView,
  ReportRow,
  SummaryKind,
  SummaryLine,
  TrackingIdQuestion,
  What,
} from "../src/lib/api/read";

export const DAY = "2026-10-07";
export const ORDER = "580000000000000001";
export const TRACKING = "JY0000001234";
export const pathOf = (name: string) => `C:/labels/${name}`;

// A page of the read: its file's place from 0, the page from 1.
export const at = (input: number, page: number): PageAt => ({ input, page });

// A file on New batch's list.
export const file = (name: string, more: Partial<FileCheck> = {}): FileCheck => ({
  path: pathOf(name),
  name,
  sha256: name,
  size: 1,
  time: "09:00",
  pages: 4,
  used_in_batch: null,
  problem: null,
  ...more,
});

// A file of a read.
export const input = (name: string, orders = 0, more: Partial<InputView> = {}): InputView => ({
  path: pathOf(name),
  name,
  pages: 4,
  orders,
  shops: [],
  ...more,
});

// What a read found wrong: a line of the summary, a file, and in it an order (`id`) or pages in none.
export const line = (kind: SummaryKind, count: number, batches: number[] = []): SummaryLine => ({ kind, count, batches });
export const fileReport = (name: string, rows: ReportRow[] = [], used_in: number[] = []): FileReport => ({
  path: pathOf(name),
  name,
  used_in,
  rows,
});
export const reportRow = (pages: number | [number, number], id: string | null, ...what: What[]): ReportRow => ({
  pages: typeof pages === "number" ? [pages, pages] : pages,
  order_id: id,
  what,
});
export const noOrderId = (pages: number | [number, number]) =>
  reportRow(pages, null, { kind: "not_read", reason: "no_order_id" });

// A copy of an order: its place in the batch and its file's number.
export const copy = (n: number, file: number, more: Partial<RepeatCopy> = {}): RepeatCopy => ({
  copy: n,
  file,
  page_start: 1,
  page_end: 1,
  courier: "J&T Express",
  tracking_id: TRACKING,
  ...more,
});
export const repeated = (id: string, copies: RepeatCopy[], more: Partial<RepeatView> = {}): RepeatView => ({
  order_id: id,
  difference: null,
  copies,
  kept: copies[0]?.copy ?? null,
  picked: false,
  saved: null,
  ...more,
});

// The questions a problem's Fix asks, each about a page of a.pdf.
export const askOrderId = (page: number, more: Partial<OrderIdQuestion> = {}): OrderIdQuestion => ({
  at: at(0, page),
  file: "a.pdf",
  last: page,
  guess: null,
  ...more,
});
export const askTrackingId = (id: string, more: Partial<TrackingIdQuestion> = {}): TrackingIdQuestion => ({
  order_id: id,
  at: at(0, 4),
  file: "a.pdf",
  courier: null,
  guess: null,
  ...more,
});
export const askCourier = (key: string, more: Partial<CourierQuestion> = {}): CourierQuestion => ({
  key,
  logos: [],
  forms: ["J&T Express", "SiCepat"],
  order_ids: [ORDER],
  at: at(0, 6),
  file: "a.pdf",
  tracking_id: TRACKING,
  ...more,
});
export const questions = (more: Partial<QuestionsView> = {}): QuestionsView => ({
  order_ids: [],
  tracking_ids: [],
  couriers: [],
  ...more,
});
export const logo = (more: Partial<LogoView> = {}): LogoView => ({
  hash: "0123456789abcdef",
  pages: 1,
  orders: 1,
  picture: null,
  page: null,
  tracking_id: null,
  files: [0],
  ...more,
});

// A group of the Sort screen, and its plan.
export const planRow = (index: number, code: string, more: Partial<PlanRow> = {}): PlanRow =>
  ({
    kind: "entry",
    index,
    code,
    name: `Group ${code}`,
    orders: 4,
    runs: [{ items: [{ name: "Blue cup", variant: "", quantity: 1, sku: null }], orders: 4 }],
    pages: 4,
    file_name: `3-${code}`,
    skipped: false,
    duplicate_of: null,
    ...more,
  }) as PlanRow;
export const planView = (rows: PlanRow[] = [], more: Partial<PlanView> = {}): PlanView => ({
  rows,
  has_duplicate_names: false,
  no_groups: false,
  sort_rule: "Default",
  rules: ["Default", "Evening"],
  reminders: [],
  ...more,
});

// A read of `files`, by name or as read, with nothing wrong unless the caller says otherwise.
export const readOf = (files: (string | InputView)[], more: Partial<ReadResult> = {}): ReadResult => {
  const inputs = files.map((one) => (typeof one === "string" ? input(one) : one));
  return {
    files: inputs.length,
    inputs,
    batch_shops: [...new Set(inputs.flatMap((one) => one.shops))],
    pages: inputs.reduce((sum, one) => sum + one.pages, 0),
    orders: inputs.reduce((sum, one) => sum + one.orders, 0),
    already_saved: 0,
    report: { summary: [], files: inputs.map((one) => fileReport(one.name)) },
    questions: questions(),
    amend: null,
    couriers: ["J&T Express", "SiCepat"],
    courier_codes: ["jnt", "sicepat"],
    profiles: [
      { courier: "jnt", courier_name: "J&T Express", name: "Default" },
      { courier: "sicepat", courier_name: "SiCepat", name: "Default" },
    ],
    any_disabled: false,
    logos: [],
    shops: { accounts: [], shops: [] },
    repeats: [],
    earlier: null,
    plan: planView(),
    ...more,
  };
};

// A group PDF of the Day screen, a batch with two of them, and a date.
export const groupPdf = (group: string, more: Partial<GroupPdfView> = {}): GroupPdfView => ({
  group,
  name: `Group ${group}`,
  file: `1-${group}.pdf`,
  orders: 3,
  pages: 3,
  contents: 2,
  runs: [{ items: [{ name: "Blue cup", variant: "Large", quantity: 1, sku: "CUP-BLUE-L" }], orders: 2 }],
  sent: null,
  printed: false,
  problem: null,
  reminders: [],
  ...more,
});
export const batchView = (batch: number, more: Partial<BatchView> = {}): BatchView => ({
  batch,
  time: "09:14",
  sort_rule: "Default",
  files: 1,
  orders: 6,
  accounts: [{ account: "Main", orders: 6 }],
  left_out: [],
  left_out_pages: [],
  pdfs: [groupPdf("SN"), groupPdf("JX")],
  warnings: [],
  errors: [],
  inputs_missing: [],
  inputs_changed: [],
  folder: `D:\\Packing\\packing-data\\${DAY}`,
  ...more,
});
export const dayOverview = (batches: BatchView[] = [], more: Partial<DayOverview> = {}): DayOverview => ({
  day: DAY,
  archived: false,
  batches,
  totals: { batches: batches.length, orders: batches.reduce((sum, one) => sum + one.orders, 0) },
  damage: null,
  older: [],
  files: { files: [], read_only: false, writable: true },
  ...more,
});

// A label profile of the parse rules.
export const profile = (name: string, courier_code: string, more: Partial<Profile> = {}): Profile => ({
  name,
  courier_code,
  enabled: true,
  logos: [],
  tracking_ids: [],
  keywords: [],
  ...more,
});
