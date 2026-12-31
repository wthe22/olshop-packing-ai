// The Search screen's state and commands: the filter boxes turned into filter text by the engine's
// printer, the search over a range of dates or all of them, read by the back end date by date and
// handed over a page at a time as the list is scrolled, and **Export** of what it finds. Searching
// changes nothing. A search and an export show how far they have come, and **Cancel** stops them.
// The markup is `SearchScreen.svelte`.

import { save } from "@tauri-apps/plugin-dialog";
import * as api from "./api/search";
import { rulesList, treeToFilter } from "./api/rules";
import type { Courier } from "./api/couriers";
import { accountsList, NO_ACCOUNT } from "./api/accounts";
import { newRow, newTree, toRustTree, type UiTree } from "./conditions";
import { texts } from "../texts";
import { formatDay } from "../dates";
import { presetRange, rangePresets, type DateRange, type RangePreset } from "./searchRange";

// What the back end answers for work **Cancel** stopped.
const STOPPED = "The search was stopped.";

// An order saved in two batches of a date has a card for each.
const key = (row: api.SearchRow) => `${row.day} ${row.batch} ${row.order_id}`;

// The work that may run: the search's pages and an export.
export type Job = "search" | "more" | "export";
// How far the running work has come: the dates read.
export type SearchProgress = api.Progress & { stage: Job };

// The boxes as the owner left them: Search opens with them again while the program runs. The dates
// are not kept; they start as the last 7 days each time.
let keptTree: UiTree | null = null;

export class Search {
  tree = $state<UiTree>(keptTree ?? firstTree());
  preset = $state<RangePreset>(FIRST_PRESET);
  // The range's two dates as shown; kept under *All dates*, so *Custom range* finds them again.
  range = $state<DateRange>({ from: "", to: "" });
  // The work running: **Cancel** stands in **Search**'s place.
  running = $state<Job | null>(null);
  progress = $state<SearchProgress | null>(null);
  // A filter that does not parse, or a failed command.
  error = $state<string | null>(null);
  // The rows handed over so far, in the order shown. Raw: never changed in place.
  rows = $state.raw<api.SearchRow[]>([]);
  // Where the search shown stands; `null` before its first row and after any change, so the rows on
  // screen always match the boxes and the scope shown.
  page = $state.raw<api.SearchPage | null>(null);
  // **Cancel** stopped the search shown: no more rows come.
  cancelled = $state(false);
  // The rows newest first; oldest first by default. Changing it searches again.
  newestFirst = $state(false);
  // The rows whose details are open.
  traced = $state.raw(new Set<string>());
  // The file the last **Export** wrote, until the next search.
  exported = $state<string | null>(null);
  // For the Courier and Account boxes' lists; the accounts end with *No account*.
  couriers = $state<Courier[]>([]);
  accounts = $state<string[]>([]);
  // The row a single click just opened or closed, so the double click it starts can undo it.
  private clicked: string | null = null;
  // Counts the searches started and the work cancelled, so a late answer is dropped.
  private runs = 0;

  // The viewed date and today, which the choices of dates count from.
  private readonly day: () => string;
  private readonly today: () => string;

  constructor(day: () => string, today: () => string) {
    this.day = day;
    this.today = today;
    keptTree = this.tree;
    this.setFirstDates();
  }

  get busy() {
    return this.running !== null;
  }

  private setFirstDates = () => {
    this.preset = FIRST_PRESET;
    this.range = presetRange(FIRST_PRESET, this.day(), this.today(), this.range) ?? this.range;
  };

  // The Dates list.
  presets = () => rangePresets(this.day(), this.today());

  loadCouriers = async () => {
    try {
      this.couriers = (await rulesList()).couriers;
      this.accounts = [...(await accountsList()).map((account) => account.name), NO_ACCOUNT];
    } catch (e) {
      this.error = String(e);
    }
  };

  invalidate = () => {
    this.error = null;
    this.rows = [];
    this.page = null;
    this.cancelled = false;
    this.exported = null;
    this.traced = new Set();
  };

  // A box or the dates changed: running work no longer matches them and stops.
  edited = () => {
    if (this.running) void this.cancel();
    this.invalidate();
  };

  setPreset = (preset: RangePreset) => {
    this.preset = preset;
    this.range = presetRange(preset, this.day(), this.today(), this.range) ?? this.range;
    this.edited();
  };

  // A date typed or picked: the range is the owner's own from then on.
  setRange = (range: DateRange) => {
    this.preset = "custom";
    this.range = range;
    this.edited();
  };

  // **Reset**: the boxes and the dates as Search first opens them.
  reset = () => {
    this.tree = firstTree();
    keptTree = this.tree;
    this.setFirstDates();
    this.edited();
  };

  // **Search** (or Enter in a box): the first page for the boxes and scope shown.
  run = async () => {
    const run = ++this.runs;
    this.running = "search";
    this.progress = null;
    this.invalidate();
    try {
      const filter = await treeToFilter(toRustTree(this.tree));
      const range = this.preset === "all" ? null : this.range;
      const page = await api.searchOrders(filter, range, this.newestFirst, (news) => this.take(run, news));
      if (run !== this.runs) return;
      this.settle(page);
    } catch (e) {
      if (run === this.runs) this.failed(e);
    }
  };

  // A date read: its rows join the list, and are shown while the first page is still read.
  private take = (run: number, news: api.SearchNews) => {
    if (run !== this.runs) return;
    if (news.rows.length > 0) this.rows = [...this.rows, ...news.rows];
    if (this.running === "search" && this.rows.length > 0) {
      this.page = { found: this.rows.length, batches: 0, finished: false, more: false };
    }
    this.progress = { stage: this.running === "more" ? "more" : "search", done: news.done, all: news.all };
  };

  private settle = (page: api.SearchPage) => {
    this.page = page;
    this.running = null;
    this.progress = null;
  };

  private failed = (e: unknown) => {
    if (String(e) !== STOPPED) this.error = String(e);
    // The end of the list asks for no page again: the next one would fail the same way.
    if (this.page) this.page = { ...this.page, more: false };
    this.running = null;
    this.progress = null;
  };

  // The list was scrolled near its end: the next page.
  showMore = async () => {
    if (!this.page?.more || this.running) return;
    const run = this.runs;
    this.running = "more";
    this.progress = null;
    try {
      const page = await api.searchMore((news) => this.take(run, news));
      if (run === this.runs) this.settle(page);
    } catch (e) {
      if (run === this.runs) this.failed(e);
    }
  };

  // **Cancel**: the running work stops. A search keeps the rows it has handed over and finds no more.
  cancel = async () => {
    const job = this.running;
    this.runs += 1;
    this.running = null;
    this.progress = null;
    if (job === "more" && this.page) this.page = { ...this.page, more: false };
    if (job === "search" || job === "more") this.cancelled = true;
    try {
      await api.cancelSearch();
    } catch (e) {
      this.error = String(e);
    }
  };

  // Work other than the pages: its progress shown, `null` when it failed or was cancelled.
  private job = async <T>(kind: Job, call: (onProgress: (progress: api.Progress) => void) => Promise<T>) => {
    const run = this.runs;
    this.running = kind;
    this.progress = null;
    this.error = null;
    try {
      return await call((progress) => {
        if (run === this.runs) this.progress = { stage: kind, ...progress };
      });
    } catch (e) {
      if (run === this.runs && String(e) !== STOPPED) this.error = String(e);
      return null;
    } finally {
      if (run === this.runs) {
        this.running = null;
        this.progress = null;
      }
    }
  };

  // **Export**: every order the search finds, in the order shown, into a CSV file the owner names.
  exportCsv = async () => {
    if (!this.page || this.page.found === 0) return;
    this.error = null;
    try {
      const path = await save({
        defaultPath: texts.search.exportName(this.today()),
        filters: [{ name: "CSV", extensions: ["csv"] }],
      });
      if (!path) return;
      const done = await this.job("export", (onProgress) => api.exportCsv(path, onProgress).then(() => true));
      if (done) this.exported = path.split(/[\\/]/).pop() ?? path;
    } catch (e) {
      this.error = String(e);
    }
  };

  // The *Saved* head: oldest first, or newest first; a search shown is searched again in that order.
  toggleOrder = async () => {
    this.newestFirst = !this.newestFirst;
    if (this.page) await this.run();
  };

  isTraced = (row: api.SearchRow) => this.traced.has(key(row));

  // A click on a card opens or closes its details. A drag or a double click selects text instead
  // and leaves the details as they were: `selecting` says the click ended a selection, and a double
  // click's second click undoes its first.
  clickCard = (row: api.SearchRow, clicks: number, selecting: boolean) => {
    if (clicks === 1 && !selecting) {
      this.toggleTrace(row);
      this.clicked = key(row);
    } else if (clicks === 2 && this.clicked === key(row)) {
      this.toggleTrace(row);
      this.clicked = null;
    }
  };

  toggleTrace = (row: api.SearchRow) => {
    this.traced = flip(this.traced, key(row));
  };
}

// The dates Search starts with: the last 7 days, today among them.
const FIRST_PRESET: RangePreset = "week";

// The two IDs the owner looks up, Order ID and Tracking ID, each *contains*, so part of an ID finds
// it. A box left empty holds every order.
function firstTree(): UiTree {
  const tree = newTree();
  tree.root.children.push(newRow("order_id"), newRow("tracking_id"));
  return tree;
}

function flip(set: Set<string>, item: string): Set<string> {
  const flipped = new Set(set);
  if (!flipped.delete(item)) flipped.add(item);
  return flipped;
}

// The Qty Total at the foot of a card's items, when it says more than its one item line: an order of
// several lines, or a total the item lines do not add up to.
export function totalLine(row: api.SearchRow): number | null {
  const total = row.total_quantity;
  if (total === null) return null;
  const sum = row.items.reduce((all, item) => all + item.quantity, 0);
  return row.items.length > 1 || sum !== total ? total : null;
}

// One line of a card's details above its input file and group: its head and its value.
export interface DetailLine {
  head: string;
  text: string;
}

// The details' lines above the input file and group, each only when the label prints it: the
// receiver's province, city and district; the ship-by date; the weight; the account when the card
// shows a shop of another name.
export function detailLines(row: api.SearchRow): DetailLine[] {
  const words = texts.search;
  const heads = words.details;
  const lines: DetailLine[] = [];
  const add = (head: string, text: string) => lines.push({ head, text });
  const area = [row.area.province, row.area.city, row.area.district].filter((part) => part).join(", ");
  if (area) add(heads.address, area);
  if (row.ship_by) add(heads.shipBy, formatDay(row.ship_by));
  if (row.weight !== "not_printed") add(heads.weight, words.grams(row.weight.grams));
  if (row.shop !== null && row.shop !== row.account) add(heads.account, row.account);
  return lines;
}
