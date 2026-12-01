// The Search screen's state and commands: the filter boxes turned into filter text by the engine's
// printer, the search on the index over a range of dates or all of them, the ticked rows and their
// reprint. Searching changes nothing; only **Reprint** writes a file, and it asks first when a
// ticked order was printed again before. A search shows how far it has come and **Cancel** stops it.
// The markup is `SearchScreen.svelte`.

import { listen } from "@tauri-apps/api/event";
import { save } from "@tauri-apps/plugin-dialog";
import * as api from "./api/search";
import { searchCsv } from "./searchCsv";
import { rulesList, treeToFilter, type Courier } from "./api/rules";
import { accountsList } from "./api/accounts";
import { newRow, newTree, toRustTree, type UiTree } from "./conditions";
import { texts } from "../texts";
import { formatDay, formatShortDay } from "../dates";
import { confirmBox } from "./confirm.svelte";
import { presetRange, rangePresets, type DateRange, type RangePreset } from "./searchRange";

// While the index is being built the search is asked again after this many milliseconds.
const LOADING_RETRY_MS = 500;
// The cards drawn at first, and added each time the list is scrolled near its end: drawing every card
// of a large result at once holds the window for many seconds. Sized for a slow PC (about 5 ms a card).
export const CARDS_AT_ONCE = 100;

const key = (row: { day: string; order_id: string }) => `${row.day} ${row.order_id}`;

// The boxes as the owner left them: Search opens with them again while the program runs. The dates
// are not kept; they start from the viewed day each time.
let keptTree: UiTree | null = null;

export class Search {
  tree = $state<UiTree>(keptTree ?? firstTree());
  preset = $state<RangePreset>("viewed");
  // The range's two dates as shown; kept under *All days*, so *Custom range* finds them again.
  range = $state<DateRange>({ from: "", to: "" });
  busy = $state(false);
  // A search runs: **Cancel** stands in **Search**'s place.
  searching = $state(false);
  // How far the running search has come: the index being built, then the dates searched; `null`
  // until the first is told.
  progress = $state<SearchProgress | null>(null);
  // A filter that does not parse, or a failed command.
  error = $state("");
  // The last search's rows; `null` before the first and after any change, so the rows on screen
  // always match the boxes and the scope shown. Raw: a search of every date returns hundreds of
  // thousands of rows, never changed in place.
  result = $state.raw<api.SearchResults | null>(null);
  // The ticked rows by `key`: a set, as **Select all** may tick hundreds of thousands.
  ticked = $state.raw(new Set<string>());
  // The rows newest first; oldest first as the index gives them by default. Changing it keeps the rows.
  newestFirst = $state(false);
  // How many of the rows have a card.
  shown = $state(CARDS_AT_ONCE);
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
  // The rows in the order shown, sorted once for each result and order.
  private sorted: { from: api.SearchRow[]; newestFirst: boolean; rows: api.SearchRow[] } | null = null;
  // Counts the searches started, so the answer of one cancelled or replaced is dropped.
  private runs = 0;
  // The next ask while the index is being built.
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
    this.error = "";
    this.result = null;
    this.exported = null;
    this.ticked = new Set();
    this.traced = new Set();
    this.shown = CARDS_AT_ONCE;
  };

  // A box or the dates changed: a running search no longer matches them and stops.
  edited = () => {
    if (this.searching) this.cancel();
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
    this.invalidate();
  };

  // **Search** (or Enter in a box): a new search, the last reprint's line gone.
  run = async () => {
    this.made = null;
    this.findings = [];
    await this.find();
  };

  // The rows for the boxes and scope shown; asked again while the index is being built.
  private find = async () => {
    const run = ++this.runs;
    this.busy = true;
    this.searching = true;
    this.invalidate();
    const unlisten = await listen<api.Progress>("search-progress", (event) => {
      if (run === this.runs) this.progress = { stage: "searching", ...event.payload };
    });
    let again = false;
    try {
      const filter = await treeToFilter(toRustTree(this.tree));
      const result = await api.searchOrders(filter, this.preset === "all" ? null : this.range);
      if (run === this.runs) again = this.take(result);
    } catch (e) {
      if (run === this.runs) this.error = String(e);
    }
    unlisten();
    if (run !== this.runs) return;
    if (again) this.retry = setTimeout(this.find, LOADING_RETRY_MS);
    else this.stopped();
  };

  // A search's answer: the index still being built (true: ask again), or the rows. A search that
  // finds one order ticks it, so a scanned tracking ID is one click from its reprint.
  private take = (result: api.SearchResults): boolean => {
    if (result.loading) {
      this.progress = { stage: "loading", ...result.loading };
      return true;
    }
    this.result = result;
    if (result.rows.length === 1 && !result.rows[0].archived) this.ticked = new Set([key(result.rows[0])]);
    return false;
  };

  private stopped = () => {
    this.busy = false;
    this.searching = false;
    this.progress = null;
  };

  // **Cancel**: the running search stops and shows nothing.
  cancel = async () => {
    this.runs += 1;
    clearTimeout(this.retry);
    this.stopped();
    try {
      await api.cancelSearch();
    } catch (e) {
      this.error = String(e);
    }
  };

  // The last search's rows in the order chosen at the *Saved* head.
  rows = () => {
    const from = this.result?.rows ?? [];
    if (this.sorted?.from !== from || this.sorted.newestFirst !== this.newestFirst) {
      this.sorted = { from, newestFirst: this.newestFirst, rows: sortedRows(from, this.newestFirst) };
    }
    return this.sorted.rows;
  };

  // The rows that have a card; the rest come as the list is scrolled.
  shownRows = () => this.rows().slice(0, this.shown);

  // The list was scrolled near its end: cards for the next rows.
  showMore = () => {
    this.shown = Math.min(this.shown + CARDS_AT_ONCE, this.result?.rows.length ?? 0);
  };

  // **Export**: the rows as shown, into a CSV file the owner names.
  exportCsv = async () => {
    const rows = this.rows();
    if (rows.length === 0) return;
    this.error = "";
    try {
      const path = await save({
        defaultPath: texts.search.exportName(this.today()),
        filters: [{ name: "CSV", extensions: ["csv"] }],
      });
      if (!path) return;
      await api.exportCsv(path, searchCsv(rows));
      this.exported = path.split(/[\\/]/).pop() ?? path;
    } catch (e) {
      this.error = String(e);
    }
  };

  // The *Saved* head: oldest first, or newest first.
  toggleOrder = () => {
    this.newestFirst = !this.newestFirst;
  };

  isTicked = (row: api.SearchRow) => this.ticked.has(key(row));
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

  // The rows a tick can take: an order of an archived date has none.
  private tickable = () => this.result?.rows.filter((row) => !row.archived) ?? [];

  // **Select all**: every row the filter found that can be ticked, or none.
  selectAll = (all: boolean) => {
    this.ticked = new Set(all ? this.tickable().map(key) : []);
  };

  clear = () => {
    this.ticked = new Set();
  };

  allTicked = () => {
    const tickable = this.tickable().length;
    return tickable > 0 && this.ticked.size === tickable;
  };

  // Some rows ticked, not all: the head row's tick shows a dash.
  someTicked = () => this.ticked.size > 0 && !this.allTicked();

  tickedRows = () => this.result?.rows.filter(this.isTicked) ?? [];

  // The ticked orders that were printed again before.
  reprintedBefore = () => this.tickedRows().filter((row) => row.reprints.length > 0).length;

  // **Reprint `<n>` orders**: one PDF of the ticked orders' label pages, written into today. The
  // rows are searched again afterwards, so the orders just printed carry their mark.
  reprint = async () => {
    const rows = this.tickedRows();
    if (rows.length === 0) return;
    const before = this.reprintedBefore();
    if (before > 0) {
      if (!(await confirmBox.ask(texts.search.askAgain(before, rows.length)))) return;
    }
    this.busy = true;
    this.made = null;
    this.findings = [];
    this.error = "";
    try {
      const result = await api.reprint(rows.map((row) => ({ day: row.day, order_id: row.order_id })));
      this.made = result.made;
      this.findings = result.errors;
      if (result.made) {
        this.onReprinted();
        await this.find();
        this.ticked = new Set();
      }
    } catch (e) {
      this.error = String(e);
    }
    this.busy = false;
  };
}

// How far a search has come: the dates the index has read while it is built, then the dates searched.
export type SearchProgress = api.Progress & { stage: "loading" | "searching" };

// One row: the Order ID, the box the owner fills first; *contains*, so part of an ID finds it.
function firstTree(): UiTree {
  const tree = newTree();
  tree.root.children.push(newRow("order_id"));
  return tree;
}

// The rows by the date and batch they were saved in, oldest or newest first; the orders of one batch
// stay in their printing order either way.
export function sortedRows(rows: api.SearchRow[], newestFirst: boolean): api.SearchRow[] {
  const direction = newestFirst ? -1 : 1;
  const saved = (a: api.SearchRow, b: api.SearchRow) => a.day.localeCompare(b.day) || a.batch - b.batch;
  return [...rows].sort((a, b) => direction * saved(a, b));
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
