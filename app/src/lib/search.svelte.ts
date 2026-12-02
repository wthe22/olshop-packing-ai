// The Search screen's state and commands: the filter boxes turned into filter text by the engine's
// printer, the search over a range of dates or all of them, read by the back end date by date and
// handed over a page at a time as the list is scrolled, the ticked rows and their reprint. Searching
// changes nothing; only **Reprint** writes a file, and it asks first when a ticked order was printed
// again before. A search, an export and a reprint of every order found show how far they have come,
// and **Cancel** stops them. The markup is `SearchScreen.svelte`.

import { save } from "@tauri-apps/plugin-dialog";
import * as api from "./api/search";
import { rulesList, treeToFilter, type Courier } from "./api/rules";
import { accountsList } from "./api/accounts";
import { newRow, newTree, toRustTree, type UiTree } from "./conditions";
import { texts } from "../texts";
import { formatDay, formatShortDay } from "../dates";
import { confirmBox } from "./confirm.svelte";
import { presetRange, rangePresets, type DateRange, type RangePreset } from "./searchRange";

// While the dates' summaries are being read the search is asked again after this many milliseconds.
const LOADING_RETRY_MS = 500;
// What the back end answers for work **Cancel** stopped.
const STOPPED = "The search was stopped.";

const key = (row: { day: string; order_id: string }) => `${row.day} ${row.order_id}`;
// The order a key names: the date is the first ten characters.
const choice = (key: string): api.ReprintChoice => ({ day: key.slice(0, 10), order_id: key.slice(11) });

// The work that may run: the search's pages, an export, Select all's count and a reprint.
export type Job = "search" | "more" | "export" | "count" | "reprint";
// How far the running work has come: the dates' summaries being read, then the dates read.
export type SearchProgress = api.Progress & { stage: Job | "loading" };

// The boxes as the owner left them: Search opens with them again while the program runs. The dates
// are not kept; they start from the viewed day each time.
let keptTree: UiTree | null = null;

export class Search {
  tree = $state<UiTree>(keptTree ?? firstTree());
  preset = $state<RangePreset>("viewed");
  // The range's two dates as shown; kept under *All days*, so *Custom range* finds them again.
  range = $state<DateRange>({ from: "", to: "" });
  // The work running: **Cancel** stands in **Search**'s place.
  running = $state<Job | null>(null);
  progress = $state<SearchProgress | null>(null);
  // A filter that does not parse, or a failed command.
  error = $state<string | null>(null);
  // The rows handed over so far, in the order shown. Raw: never changed in place.
  rows = $state.raw<api.SearchRow[]>([]);
  // Where the search shown stands; `null` before the first and after any change, so the rows on
  // screen always match the boxes and the scope shown.
  page = $state.raw<api.SearchPage | null>(null);
  // **Cancel** stopped the search shown: no more rows come.
  cancelled = $state(false);
  // **Select all**: every order the search finds is ticked, but the ones in `ticked`; otherwise
  // `ticked` holds the ticked rows by `key`.
  all = $state(false);
  ticked = $state.raw(new Set<string>());
  // The rows newest first; oldest first by default. Changing it searches again.
  newestFirst = $state(false);
  // The rows whose details are open.
  traced = $state.raw(new Set<string>());
  made = $state<api.ReprintMade | null>(null);
  // The file the last **Export** wrote, until the next search.
  exported = $state<string | null>(null);
  // The verifier's findings of a reprint that was not kept.
  findings = $state<string[]>([]);
  // For the Courier and Account boxes' lists.
  couriers = $state<Courier[]>([]);
  accounts = $state<string[]>([]);
  // The row a single click just ticked or unticked, so the double click it starts can undo it.
  private clicked: string | null = null;
  // Counts the searches started and the work cancelled, so a late answer is dropped.
  private runs = 0;
  // The next ask while the dates' summaries are being read.
  private retry: ReturnType<typeof setTimeout> | undefined;

  // The viewed date and today, which the choices of dates count from; and what lets the Day screen
  // and the panel recount after a reprint.
  private readonly day: () => string;
  private readonly today: () => string;
  private readonly onReprinted: () => void;

  constructor(day: () => string, today: () => string, onReprinted: () => void) {
    this.day = day;
    this.today = today;
    this.onReprinted = onReprinted;
    keptTree = this.tree;
    this.setFirstDates();
  }

  get busy() {
    return this.running !== null;
  }

  private setFirstDates = () => {
    this.preset = this.presets()[0];
    this.range = { from: this.day(), to: this.day() };
  };

  // The Dates list.
  presets = () => rangePresets(this.day(), this.today());

  loadCouriers = async () => {
    try {
      this.couriers = (await rulesList()).couriers;
      this.accounts = (await accountsList()).map((account) => account.name);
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
    this.all = false;
    this.ticked = new Set();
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
    this.made = null;
    this.findings = [];
    this.edited();
  };

  // **Search** (or Enter in a box): a new search, the last reprint's line gone.
  run = async () => {
    this.made = null;
    this.findings = [];
    await this.find();
  };

  // The first page for the boxes and scope shown; asked again while the summaries are read.
  private find = async () => {
    const run = ++this.runs;
    clearTimeout(this.retry);
    this.running = "search";
    this.progress = null;
    this.invalidate();
    try {
      const filter = await treeToFilter(toRustTree(this.tree));
      const range = this.preset === "all" ? null : this.range;
      const page = await api.searchOrders(filter, range, this.newestFirst, (news) => this.take(run, news));
      if (run !== this.runs) return;
      if (page.loading) {
        this.progress = { stage: "loading", ...page.loading };
        this.retry = setTimeout(this.find, LOADING_RETRY_MS);
        return;
      }
      this.settle(page);
    } catch (e) {
      if (run === this.runs) this.failed(e);
    }
  };

  // A date read: its rows join the list.
  private take = (run: number, news: api.SearchNews) => {
    if (run !== this.runs) return;
    if (news.rows.length > 0) this.rows = [...this.rows, ...news.rows];
    this.progress = { stage: this.running === "more" ? "more" : "search", done: news.done, all: news.all };
    this.tickTheOne();
  };

  private settle = (page: api.SearchPage) => {
    this.page = page;
    this.running = null;
    this.progress = null;
    this.tickTheOne();
  };

  // A search that finds one order ticks it, so a scanned tracking ID is one click from its reprint.
  private tickTheOne = () => {
    const page = this.page;
    const [only] = this.rows;
    if (page?.finished && page.found === 1 && only && !only.archived && !this.all && this.ticked.size === 0) {
      this.ticked = new Set([key(only)]);
    }
  };

  private failed = (e: unknown) => {
    if (String(e) !== STOPPED) this.error = String(e);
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
    clearTimeout(this.retry);
    this.running = null;
    this.progress = null;
    if (job === "search" && this.rows.length > 0) {
      const tickable = this.rows.filter((row) => !row.archived).length;
      this.page = { loading: null, found: this.rows.length, tickable, batches: 0, finished: false, more: false };
    }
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
    if (this.page) await this.find();
  };

  isTicked = (row: api.SearchRow) => !row.archived && (this.all ? !this.ticked.has(key(row)) : this.ticked.has(key(row)));
  isTraced = (row: api.SearchRow) => this.traced.has(key(row));

  toggle = (row: api.SearchRow) => {
    this.ticked = flip(this.ticked, key(row));
  };

  // A click on a card opens or closes its details; only its tick ticks it. A drag or a double click
  // selects text instead and leaves the details as they were: `selecting` says the click ended a
  // selection, and a double click's second click undoes its first.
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

  // The rows handed over that a tick can take: an order of an archived date has none.
  private tickable = () => this.rows.filter((row) => !row.archived);

  // **Select all**: every order the search finds that can be ticked, the ones not handed over yet
  // too; after **Cancel**, the rows shown. Or none.
  selectAll = (on: boolean) => {
    this.all = on && !this.cancelled;
    this.ticked = new Set(on && this.cancelled ? this.tickable().map(key) : []);
  };

  clear = () => {
    this.all = false;
    this.ticked = new Set();
  };

  // Every order that can be ticked is: under Select all, none unticked; otherwise each row ticked
  // and none to come.
  allTicked = () => {
    if (this.all) return this.ticked.size === 0;
    const tickable = this.tickable().length;
    const whole = this.cancelled || (this.page?.finished && tickable === this.page.tickable);
    return Boolean(whole) && tickable > 0 && this.ticked.size === tickable;
  };

  // Some rows ticked, not all: the head row's tick shows a dash.
  someTicked = () => (this.all ? this.ticked.size > 0 : this.ticked.size > 0 && !this.allTicked());

  // How many are ticked; `null` under Select all until every date is read.
  tickedCount = (): number | null => {
    if (!this.all) return this.ticked.size;
    return this.page?.finished ? this.page.tickable - this.ticked.size : null;
  };

  anyTicked = () => (this.tickedCount() ?? 1) > 0;

  // The bar's "2 of 40 selected", "2 of 200+ selected" while more dates are to be read, or "All
  // selected" until they are.
  selectedText = () => {
    const words = texts.search;
    const found = this.page?.found ?? 0;
    const ticked = this.tickedCount();
    if (ticked === null) return words.allSelected(this.ticked.size);
    return words.selected(ticked, found, this.page?.finished ?? false);
  };

  // The ticked rows handed over that were printed again before; `null` under Select all, which
  // counts them over every date when **Reprint** is pressed.
  reprintedBefore = (): number | null => {
    if (this.all) return null;
    return this.rows.filter((row) => this.isTicked(row) && row.reprints.length > 0).length;
  };

  // **Reprint**: one PDF of the ticked orders' label pages, written into today. Under Select all
  // the back end counts the orders first, and the owner is asked with that count. The rows are
  // searched again afterwards, so the orders just printed carry their mark.
  reprint = async () => {
    if (!this.anyTicked()) return;
    const keys = [...this.ticked].map(choice);
    if (this.all) {
      const count = await this.job("count", (onProgress) => api.searchSelection(keys, onProgress));
      if (!count || count.orders === 0) return;
      if (!(await confirmBox.ask(texts.search.askAll(count.orders, count.reprinted_before)))) return;
    } else {
      const before = this.reprintedBefore() ?? 0;
      if (before > 0 && !(await confirmBox.ask(texts.search.askAgain(before, keys.length)))) return;
    }
    const selection: api.Selection = this.all ? { kind: "all", except: keys } : { kind: "orders", orders: keys };
    this.made = null;
    this.findings = [];
    const result = await this.job("reprint", (onProgress) => api.reprint(selection, onProgress));
    if (!result) return;
    this.made = result.made;
    this.findings = result.errors;
    if (result.made) {
      this.onReprinted();
      await this.find();
    }
  };
}

// One row: the Order ID, the box the owner fills first; *contains*, so part of an ID finds it.
function firstTree(): UiTree {
  const tree = newTree();
  tree.root.children.push(newRow("order_id"));
  return tree;
}

function flip(set: Set<string>, item: string): Set<string> {
  const flipped = new Set(set);
  if (!flipped.delete(item)) flipped.add(item);
  return flipped;
}

// One row's items: "Sepatu ×2, Spion Beat ×1".
export function itemsText(row: api.SearchRow): string {
  return row.items.map((item) => texts.search.item(itemName(item), item.quantity)).join(", ");
}

// An item as the row names it: "Spion Beat — honda", or the name alone without a variation.
export function itemName(item: api.SearchItem): string {
  return item.variant ? `${item.name} — ${item.variant}` : item.name;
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

// The mark of an order printed again before, and its tooltip naming each reprint:
// "Reprinted", "Reprint 1 on Wed, 7 Oct".
export function reprintedMark(row: api.SearchRow): { text: string; title: string } | null {
  if (row.reprints.length === 0) return null;
  return {
    text: texts.search.reprinted(row.reprints.length),
    title: row.reprints.map((mark) => texts.search.reprintOn(mark.number, formatShortDay(mark.day))).join("\n"),
  };
}
