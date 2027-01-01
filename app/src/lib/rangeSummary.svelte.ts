// The Summary page's state (range-summary.md): the dates and the account chosen, the summary read
// for them, how far a reading has come, and the sort of its tables. A choice reads the summary
// again; **Cancel** stops a reading and shows the choice read before; **Save to PDF** saves the
// summary shown where the owner chooses.

import { save } from "@tauri-apps/plugin-dialog";
import { texts } from "../texts";
import type { Progress } from "./api/progress";
import {
  rangeSummaryCancel,
  rangeSummaryClose,
  rangeSummaryView,
  saveRangeSummaryPdf,
  type RangeChoice,
  type RangeView,
} from "./api/rangeSummary";
import { nextSort, type ContentKey, type PickKey, type SummaryOrder } from "./api/summary";
import type { DateRange } from "./searchRange";
import { summaryRange, type SummaryPreset } from "./summaryRange";

// The order the page opens in: the items most packed first, the order contents by number (the most
// ordered first).
export const RANGE_ORDER: SummaryOrder = {
  picks: { key: "units", direction: "descending" },
  contents: { key: "number", direction: "ascending" },
};

// A choice as the page shows it, kept with the summary read for it.
interface Chosen {
  preset: SummaryPreset;
  range: DateRange;
  account: string | null;
  order: SummaryOrder;
}

export class RangeSummary {
  preset = $state<SummaryPreset>("week");
  // The dates the custom range's boxes show: the dates of the summary shown once one is read.
  range = $state<DateRange>({ from: "", to: "" });
  account = $state<string | null>(null);
  order = $state<SummaryOrder>(RANGE_ORDER);
  // Raw, as every large answer that is only replaced.
  shown = $state.raw<RangeView | null>(null);
  // A reading runs; `progress` is how far it has come once its first date is read.
  reading = $state(false);
  progress = $state<Progress | null>(null);
  cancelled = $state(false);
  error = $state<string | null>(null);
  // The file just saved, until the summary shown changes.
  saved = $state<string | null>(null);
  private asked = 0;
  private read: Chosen | null = null;

  constructor(
    private readonly today: () => string,
    // A write the owner waits for (the shell's): `null` when it did not run or failed.
    private readonly waitFor: <T>(text: string, job: () => Promise<T>) => Promise<T | null>,
  ) {
    this.range = summaryRange("week", today(), this.range) ?? this.range;
  }

  choice = (): RangeChoice => ({
    range: summaryRange(this.preset, this.today(), this.range),
    account: this.account,
  });

  // Read the summary of the choice shown; a newer reading drops an older one's answer.
  load = async () => {
    const mine = ++this.asked;
    this.reading = true;
    this.progress = null;
    this.cancelled = false;
    this.error = null;
    this.saved = null;
    const asked = { preset: this.preset, range: this.range, account: this.account, order: this.order };
    try {
      const view = await rangeSummaryView(this.choice(), this.order, (progress) => {
        if (mine === this.asked) this.progress = progress;
      });
      if (mine !== this.asked) return;
      if (view === null) {
        this.cancelled = this.read === null;
        this.restore();
      } else {
        this.shown = view;
        this.range = { from: view.from, to: view.to };
        this.read = { ...asked, range: this.range };
      }
    } catch (e) {
      if (mine !== this.asked) return;
      this.error = String(e);
      this.restore();
    } finally {
      if (mine === this.asked) {
        this.reading = false;
        this.progress = null;
      }
    }
  };

  // **Cancel** stopped the reading, or it failed: the choice of the summary shown comes back.
  private restore() {
    if (!this.read) return;
    ({ preset: this.preset, range: this.range, account: this.account, order: this.order } = this.read);
  }

  // A choice of dates; *Custom* shows the boxes on the dates shown, read again once one is changed.
  choose = (preset: SummaryPreset) => {
    this.preset = preset;
    if (preset !== "custom") void this.load();
  };

  // A date typed or picked in a box; the two are put in order.
  setRange = (range: DateRange) => {
    if (!range.from || !range.to) return;
    this.preset = "custom";
    this.range = range.from <= range.to ? range : { from: range.to, to: range.from };
    void this.load();
  };

  setAccount = (account: string | null) => {
    this.account = account;
    void this.load();
  };

  sortPicks = (key: PickKey) => {
    this.order = { ...this.order, picks: nextSort(this.order.picks, key, ["units"]) };
    void this.load();
  };

  sortContents = (key: ContentKey) => {
    this.order = { ...this.order, contents: nextSort(this.order.contents, key, ["labels"]) };
    void this.load();
  };

  cancel = () => rangeSummaryCancel().catch((e) => (this.error = String(e)));

  // The page closed: a reading is stopped and the summary kept is dropped.
  close = () => {
    this.asked += 1;
    if (this.reading) void rangeSummaryCancel().catch(() => {});
    void rangeSummaryClose().catch(() => {});
  };

  // **Save to PDF**: the summary shown, as sorted, where the owner chooses.
  save = async () => {
    const shown = this.shown;
    if (!shown || this.reading) return;
    const [choice, order, account] = [this.choice(), this.order, this.account];
    let path: string | null;
    try {
      path = await save({
        defaultPath: texts.range.fileName(shown.from, shown.to, account),
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
    } catch (e) {
      this.error = String(e);
      return;
    }
    if (!path) return;
    const chosen = path;
    const done = await this.waitFor(texts.summary.saving, () =>
      saveRangeSummaryPdf(choice, order, chosen).then(() => true),
    );
    if (done && this.shown === shown) this.saved = texts.summary.saved(chosen.split(/[\\/]/).pop() ?? chosen);
  };

  // The accounts the list offers: those with an order on the dates shown, and the one chosen.
  accounts = (): string[] => {
    const names = this.shown?.accounts ?? [];
    return this.account === null || names.includes(this.account) ? names : [...names, this.account].sort();
  };
}
